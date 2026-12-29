/* ==============================================================================
 * TheFlux FVM v2 — POSIX / Linux systemd (Root & User) & Unix Domain Socket IPC
 * Source: runtime/flux_service_posix.c
 *
 * Supports:
 *   - System (root) systemd unit: /etc/systemd/system/theflux-fvm.service
 *     Socket: /run/theflux/fvm.sock (0666)
 *   - User (non-root) systemd unit: ~/.config/systemd/user/theflux-fvm.service
 *     Socket: $XDG_RUNTIME_DIR/theflux_fvm.sock or /tmp/theflux_fvm_<uid>.sock (0600)
 *   - Native sd_notify(READY=1 / STOPPING=1) via NOTIFY_SOCKET (zero libsystemd dep)
 *   - Auto-detection: checks $FLUX_FVM_SOCKET -> user socket -> root socket
 * ============================================================================== */

#ifndef _WIN32

#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdbool.h>
#include <errno.h>
#include <signal.h>
#include <unistd.h>
#include <time.h>
#include <pthread.h>
#include <sys/types.h>
#include <sys/stat.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <fcntl.h>

#include "flux_service.h"
#include "fvm/fvm_bytecode_v2.h"

#define FLUX_SYSTEM_SOCK_DIR   "/run/theflux"
#define FLUX_SYSTEM_SOCK_PATH  "/run/theflux/fvm.sock"
#define FLUX_SYSTEM_UNIT_PATH  "/etc/systemd/system/theflux-fvm.service"
#define FLUX_UNIT_NAME         "theflux-fvm.service"

static FluxV2ExecPathFn g_PathExec = NULL;
static FluxV2ExecBufFn  g_BufExec = NULL;
static volatile sig_atomic_t g_Running = 1;
static int              g_ListenFd = -1;
static uint64_t         g_StartTimeSec = 0;
static volatile int64_t g_TotalRequests = 0;
static volatile int32_t g_ActiveWorkers = 0;
static bool             g_IsSystemService = false;
static char             g_BoundSockPath[256] = {0};
static pthread_mutex_t  g_CwdLock = PTHREAD_MUTEX_INITIALIZER;

typedef struct {
    uint32_t magic;
    uint16_t version;
    uint16_t opcode;
    uint32_t flags;
    uint32_t payload_len;
} IpcReqHdr;

typedef struct {
    uint32_t magic;
    int32_t  exit_code;
    uint32_t flags;
    uint32_t stdout_len;
    uint32_t stderr_len;
    uint32_t reserved;
    uint64_t elapsed_us;
    uint64_t instructions;
} IpcRespHdr;

static uint64_t now_us_posix(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000ULL + (uint64_t)(ts.tv_nsec / 1000ULL);
}

static uint64_t now_sec_posix(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec;
}

static void get_user_socket_path(char *buf, size_t sz) {
    const char *xdg = getenv("XDG_RUNTIME_DIR");
    if (xdg && xdg[0] != '\0') {
        struct stat st;
        if (stat(xdg, &st) == 0 && S_ISDIR(st.st_mode)) {
            snprintf(buf, sz, "%s/theflux_fvm.sock", xdg);
            return;
        }
    }
    snprintf(buf, sz, "/tmp/theflux_fvm_%lu.sock", (unsigned long)geteuid());
}

static bool resolve_user_mode(bool explicit_user) {
    return explicit_user || (geteuid() != 0);
}

void flux_service_get_endpoint(char *buf, size_t buf_sz, bool user_mode) {
    const char *env_sock = getenv("FLUX_FVM_SOCKET");
    if (env_sock && env_sock[0] != '\0') {
        snprintf(buf, buf_sz, "%s", env_sock);
        return;
    }
    if (resolve_user_mode(user_mode)) {
        get_user_socket_path(buf, buf_sz);
    } else {
        snprintf(buf, buf_sz, "%s", FLUX_SYSTEM_SOCK_PATH);
    }
}

/* Native systemd NOTIFY_SOCKET notification (zero libsystemd dependency) */
static void sd_notify_msg(const char *msg) {
    const char *nsock = getenv("NOTIFY_SOCKET");
    if (!nsock || !*nsock || !msg) return;
    int fd = socket(AF_UNIX, SOCK_DGRAM | SOCK_CLOEXEC, 0);
    if (fd < 0) return;
    struct sockaddr_un addr;
    memset(&addr, 0, sizeof(addr));
    addr.sun_family = AF_UNIX;
    size_t nlen = strlen(nsock);
    if (nlen >= sizeof(addr.sun_path)) { close(fd); return; }
    memcpy(addr.sun_path, nsock, nlen);
    socklen_t alen = (socklen_t)(offsetof(struct sockaddr_un, sun_path) + nlen);
    if (nsock[0] == '@') {
        addr.sun_path[0] = '\0'; /* abstract namespace */
    }
    (void)sendto(fd, msg, strlen(msg), 0, (struct sockaddr *)&addr, alen);
    close(fd);
}

static bool write_all_fd(int fd, const void *buf, size_t len) {
    const uint8_t *p = (const uint8_t *)buf;
    size_t sent = 0;
    while (sent < len) {
        ssize_t n = write(fd, p + sent, len - sent);
        if (n < 0) {
            if (errno == EINTR) continue;
            return false;
        }
        if (n == 0) return false;
        sent += (size_t)n;
    }
    return true;
}

static bool read_all_fd(int fd, void *buf, size_t len) {
    uint8_t *p = (uint8_t *)buf;
    size_t got = 0;
    while (got < len) {
        ssize_t n = read(fd, p + got, len - got);
        if (n < 0) {
            if (errno == EINTR) continue;
            return false;
        }
        if (n == 0) return false;
        got += (size_t)n;
    }
    return true;
}

static bool parse_exec_payload(
    const uint8_t *pay, size_t plen,
    const uint8_t **out_primary, uint32_t *out_primary_len,
    char **out_cwd, char **out_stdin,
    int *out_argc, char ***out_argv
) {
    size_t pos = 0;
    if (pos + 4 > plen) return false;
    uint32_t pr_len; memcpy(&pr_len, pay + pos, 4); pos += 4;
    if (pr_len > plen - pos) return false;
    *out_primary = pay + pos; *out_primary_len = pr_len; pos += pr_len;

    if (pos + 4 > plen) return false;
    uint32_t cwd_len; memcpy(&cwd_len, pay + pos, 4); pos += 4;
    if (cwd_len > plen - pos) return false;
    *out_cwd = (char *)malloc(cwd_len + 1);
    if (!*out_cwd) return false;
    if (cwd_len > 0) memcpy(*out_cwd, pay + pos, cwd_len);
    (*out_cwd)[cwd_len] = '\0';
    pos += cwd_len;

    if (pos + 4 > plen) { free(*out_cwd); return false; }
    uint32_t st_len; memcpy(&st_len, pay + pos, 4); pos += 4;
    if (st_len > plen - pos) { free(*out_cwd); return false; }
    *out_stdin = (char *)malloc(st_len + 1);
    if (!*out_stdin) { free(*out_cwd); return false; }
    if (st_len > 0) memcpy(*out_stdin, pay + pos, st_len);
    (*out_stdin)[st_len] = '\0';
    pos += st_len;

    if (pos + 4 > plen) { free(*out_cwd); free(*out_stdin); return false; }
    uint32_t argc_u; memcpy(&argc_u, pay + pos, 4); pos += 4;
    if (argc_u > 4096u) { free(*out_cwd); free(*out_stdin); return false; }
    char **argv = (argc_u > 0) ? (char **)calloc(argc_u, sizeof(char *)) : NULL;
    for (uint32_t i = 0; i < argc_u; i++) {
        if (pos + 4 > plen) {
            for (uint32_t j = 0; j < i; j++) free(argv[j]);
            free(argv); free(*out_cwd); free(*out_stdin);
            return false;
        }
        uint32_t alen; memcpy(&alen, pay + pos, 4); pos += 4;
        if (alen > plen - pos) {
            for (uint32_t j = 0; j < i; j++) free(argv[j]);
            free(argv); free(*out_cwd); free(*out_stdin);
            return false;
        }
        argv[i] = (char *)malloc(alen + 1);
        if (alen > 0) memcpy(argv[i], pay + pos, alen);
        argv[i][alen] = '\0';
        pos += alen;
    }
    *out_argc = (int)argc_u;
    *out_argv = argv;
    return true;
}

static uint8_t *build_exec_payload(
    const void *primary, size_t primary_len,
    const char *cwd, const char *stdin_text,
    int argc, char **argv, size_t *out_len
) {
    size_t cwd_len = cwd ? strlen(cwd) : 0;
    size_t st_len  = stdin_text ? strlen(stdin_text) : 0;
    size_t total = 4 + primary_len + 4 + cwd_len + 4 + st_len + 4;
    for (int i = 0; i < argc; i++) total += 4 + (argv[i] ? strlen(argv[i]) : 0);
    uint8_t *buf = (uint8_t *)malloc(total);
    if (!buf) return NULL;
    size_t pos = 0;
    uint32_t u;
    u = (uint32_t)primary_len; memcpy(buf + pos, &u, 4); pos += 4;
    if (primary_len > 0) { memcpy(buf + pos, primary, primary_len); pos += primary_len; }
    u = (uint32_t)cwd_len; memcpy(buf + pos, &u, 4); pos += 4;
    if (cwd_len > 0) { memcpy(buf + pos, cwd, cwd_len); pos += cwd_len; }
    u = (uint32_t)st_len; memcpy(buf + pos, &u, 4); pos += 4;
    if (st_len > 0) { memcpy(buf + pos, stdin_text, st_len); pos += st_len; }
    u = (uint32_t)argc; memcpy(buf + pos, &u, 4); pos += 4;
    for (int i = 0; i < argc; i++) {
        size_t al = argv[i] ? strlen(argv[i]) : 0;
        u = (uint32_t)al; memcpy(buf + pos, &u, 4); pos += 4;
        if (al > 0) { memcpy(buf + pos, argv[i], al); pos += al; }
    }
    *out_len = total;
    return buf;
}

static void *client_thread_fn(void *arg) {
    int cfd = *(int *)arg;
    free(arg);
    __atomic_add_fetch(&g_ActiveWorkers, 1, __ATOMIC_RELAXED);

    IpcReqHdr hdr;
    if (!read_all_fd(cfd, &hdr, sizeof(hdr)) ||
        hdr.magic != FLUX_IPC_MAGIC || hdr.version != FLUX_IPC_VERSION ||
        hdr.payload_len > 64u * 1024u * 1024u) {
        close(cfd);
        __atomic_sub_fetch(&g_ActiveWorkers, 1, __ATOMIC_RELAXED);
        return NULL;
    }

    uint8_t *pay = NULL;
    if (hdr.payload_len > 0) {
        pay = (uint8_t *)malloc(hdr.payload_len + 1);
        if (!pay || !read_all_fd(cfd, pay, hdr.payload_len)) {
            free(pay);
            close(cfd);
            __atomic_sub_fetch(&g_ActiveWorkers, 1, __ATOMIC_RELAXED);
            return NULL;
        }
        pay[hdr.payload_len] = 0;
    }

    IpcRespHdr rh;
    memset(&rh, 0, sizeof(rh));
    rh.magic = FLUX_IPC_MAGIC;
    char *out_stdout = NULL; size_t out_stdout_len = 0;
    char *out_stderr = NULL; size_t out_stderr_len = 0;
    uint64_t t0 = now_us_posix();

    if (hdr.opcode == FLUX_IPC_OP_PING) {
        rh.exit_code = 0;
    } else if (hdr.opcode == FLUX_IPC_OP_STATS) {
        FluxIpcStats st;
        memset(&st, 0, sizeof(st));
        uint64_t hits = 0, misses = 0; size_t entries = 0;
        fvm_cache_stats(&hits, &misses, &entries);
        st.uptime_sec = now_sec_posix() - g_StartTimeSec;
        st.total_requests = (uint64_t)__atomic_load_n(&g_TotalRequests, __ATOMIC_RELAXED);
        st.cache_hits = hits;
        st.cache_misses = misses;
        st.cached_modules = (uint32_t)entries;
        st.active_workers = (uint32_t)__atomic_load_n(&g_ActiveWorkers, __ATOMIC_RELAXED);
        st.pid = (uint32_t)getpid();
        st.is_system_service = g_IsSystemService ? 1u : 0u;
        out_stdout = (char *)malloc(sizeof(st));
        if (out_stdout) {
            memcpy(out_stdout, &st, sizeof(st));
            out_stdout_len = sizeof(st);
        }
        rh.exit_code = 0;
    } else if (hdr.opcode == FLUX_IPC_OP_CACHE_CLEAR) {
        fvm_cache_clear();
        rh.exit_code = 0;
    } else if (hdr.opcode == FLUX_IPC_OP_SHUTDOWN) {
        rh.exit_code = 0;
        g_Running = 0;
        if (g_ListenFd >= 0) shutdown(g_ListenFd, SHUT_RDWR);
    } else if (hdr.opcode == FLUX_IPC_OP_EXEC_PATH || hdr.opcode == FLUX_IPC_OP_EXEC_BUFFER) {
        __atomic_add_fetch(&g_TotalRequests, 1, __ATOMIC_RELAXED);
        const uint8_t *primary = NULL; uint32_t pr_len = 0;
        char *cwd = NULL; char *stdin_s = NULL; int argc = 0; char **argv = NULL;
        if (pay && parse_exec_payload(pay, hdr.payload_len, &primary, &pr_len, &cwd, &stdin_s, &argc, &argv)) {
            bool cache_hit = false;
            uint64_t insns = 0;
            int rc = 1;
            char prev_cwd[1024] = {0};
            bool changed_cwd = false;
            if (cwd && cwd[0] != '\0') {
                pthread_mutex_lock(&g_CwdLock);
                if (getcwd(prev_cwd, sizeof(prev_cwd) - 1) && chdir(cwd) == 0) {
                    changed_cwd = true;
                }
            }
            if (hdr.opcode == FLUX_IPC_OP_EXEC_PATH && g_PathExec) {
                char *path_z = (char *)malloc(pr_len + 1);
                if (path_z) {
                    memcpy(path_z, primary, pr_len);
                    path_z[pr_len] = '\0';
                    rc = g_PathExec(path_z, cwd, argc, argv, stdin_s[0] ? stdin_s : NULL,
                                    &cache_hit, &insns, &out_stdout, &out_stdout_len, &out_stderr, &out_stderr_len);
                    free(path_z);
                }
            } else if (hdr.opcode == FLUX_IPC_OP_EXEC_BUFFER && g_BufExec) {
                rc = g_BufExec(primary, pr_len, cwd, argc, argv, stdin_s[0] ? stdin_s : NULL,
                               &cache_hit, &insns, &out_stdout, &out_stdout_len, &out_stderr, &out_stderr_len);
            }
            if (cwd && cwd[0] != '\0') {
                if (changed_cwd && prev_cwd[0]) (void)chdir(prev_cwd);
                pthread_mutex_unlock(&g_CwdLock);
            }
            rh.exit_code = rc;
            rh.flags = cache_hit ? 1u : 0u;
            rh.instructions = insns;
            for (int i = 0; i < argc; i++) free(argv[i]);
            free(argv); free(cwd); free(stdin_s);
        } else {
            rh.exit_code = 1;
        }
    }

    rh.elapsed_us = now_us_posix() - t0;
    rh.stdout_len = (uint32_t)out_stdout_len;
    rh.stderr_len = (uint32_t)out_stderr_len;

    write_all_fd(cfd, &rh, sizeof(rh));
    if (out_stdout && out_stdout_len > 0) write_all_fd(cfd, out_stdout, out_stdout_len);
    if (out_stderr && out_stderr_len > 0) write_all_fd(cfd, out_stderr, out_stderr_len);

    close(cfd);
    free(pay);
    free(out_stdout);
    free(out_stderr);
    __atomic_sub_fetch(&g_ActiveWorkers, 1, __ATOMIC_RELAXED);
    return NULL;
}

static void handle_sig(int sig) {
    (void)sig;
    g_Running = 0;
    if (g_ListenFd >= 0) shutdown(g_ListenFd, SHUT_RDWR);
}

static int run_unix_server(bool user_mode, bool is_systemd) {
    signal(SIGPIPE, SIG_IGN);
    struct sigaction sa;
    memset(&sa, 0, sizeof(sa));
    sa.sa_handler = handle_sig;
    sigaction(SIGINT, &sa, NULL);
    sigaction(SIGTERM, &sa, NULL);

    bool eff_user = resolve_user_mode(user_mode);
    g_IsSystemService = !eff_user;
    flux_service_get_endpoint(g_BoundSockPath, sizeof(g_BoundSockPath), eff_user);

    if (!eff_user) {
        (void)mkdir(FLUX_SYSTEM_SOCK_DIR, 0755);
    }
    unlink(g_BoundSockPath);

    int lfd = socket(AF_UNIX, SOCK_STREAM, 0);
    if (lfd < 0) {
        fprintf(stderr, "[-] socket(AF_UNIX) failed: %s\n", strerror(errno));
        return 1;
    }

    struct sockaddr_un addr;
    memset(&addr, 0, sizeof(addr));
    addr.sun_family = AF_UNIX;
    snprintf(addr.sun_path, sizeof(addr.sun_path), "%s", g_BoundSockPath);

    if (bind(lfd, (struct sockaddr *)&addr, sizeof(addr)) != 0) {
        fprintf(stderr, "[-] bind(%s) failed: %s\n", g_BoundSockPath, strerror(errno));
        close(lfd);
        return 1;
    }
    chmod(g_BoundSockPath, eff_user ? 0600 : 0666);

    if (listen(lfd, 128) != 0) {
        fprintf(stderr, "[-] listen(%s) failed: %s\n", g_BoundSockPath, strerror(errno));
        close(lfd);
        unlink(g_BoundSockPath);
        return 1;
    }

    g_ListenFd = lfd;
    g_Running = 1;
    g_StartTimeSec = now_sec_posix();
    fvm_cache_init(64);

    if (is_systemd) {
        sd_notify_msg("READY=1\nSTATUS=TheFlux FVM v2 ready");
    } else {
        printf("[+] TheFlux FVM v2 Daemon ativo em %s (PID %lu, modo %s)\n",
               g_BoundSockPath, (unsigned long)getpid(), eff_user ? "user" : "system");
        printf("[*] Pressione Ctrl+C ou execute 'fluxvm --stop' para encerrar.\n");
        fflush(stdout);
    }

    while (g_Running) {
        int cfd = accept(lfd, NULL, NULL);
        if (cfd < 0) {
            if (errno == EINTR) continue;
            if (!g_Running) break;
            usleep(10000);
            continue;
        }
        int *pfd = (int *)malloc(sizeof(int));
        if (!pfd) { close(cfd); continue; }
        *pfd = cfd;
        pthread_t tid;
        pthread_attr_t attr;
        pthread_attr_init(&attr);
        pthread_attr_setdetachstate(&attr, PTHREAD_CREATE_DETACHED);
        if (pthread_create(&tid, &attr, client_thread_fn, pfd) != 0) {
            client_thread_fn(pfd);
        }
        pthread_attr_destroy(&attr);
    }

    if (is_systemd) sd_notify_msg("STOPPING=1");
    close(lfd);
    g_ListenFd = -1;
    unlink(g_BoundSockPath);
    fvm_cache_shutdown();
    return 0;
}

/* ==============================================================================
 * Linux systemd Unit Management (Both Root System & Non-Root --user)
 * ============================================================================== */

static bool get_unit_path(bool user_mode, char *buf, size_t sz) {
    if (!resolve_user_mode(user_mode)) {
        snprintf(buf, sz, "%s", FLUX_SYSTEM_UNIT_PATH);
        return true;
    }
    const char *home = getenv("HOME");
    if (!home || !*home) return false;
    char d1[512], d2[512], d3[512];
    snprintf(d1, sizeof(d1), "%s/.config", home);
    snprintf(d2, sizeof(d2), "%s/.config/systemd", home);
    snprintf(d3, sizeof(d3), "%s/.config/systemd/user", home);
    (void)mkdir(d1, 0755);
    (void)mkdir(d2, 0755);
    (void)mkdir(d3, 0755);
    snprintf(buf, sz, "%s/%s", d3, FLUX_UNIT_NAME);
    return true;
}

int flux_service_install(const char *exe_path, bool user_mode) {
    bool eff_user = resolve_user_mode(user_mode);
    char unit_path[512];
    if (!get_unit_path(eff_user, unit_path, sizeof(unit_path))) {
        fprintf(stderr, "[-] Nao foi possivel determinar diretorio do systemd unit.\n");
        return 1;
    }

    FILE *f = fopen(unit_path, "w");
    if (!f) {
        fprintf(stderr, "[-] Erro ao gravar '%s': %s%s\n", unit_path, strerror(errno),
                eff_user ? "" : " (execute com sudo ou passe --user)");
        return 1;
    }

    fprintf(f, "[Unit]\n");
    fprintf(f, "Description=TheFlux Fast Virtual Machine v2 Resident Service (%s)\n", eff_user ? "user" : "system");
    fprintf(f, "After=network.target\n\n");
    fprintf(f, "[Service]\n");
    fprintf(f, "Type=notify\n");
    if (eff_user) {
        fprintf(f, "ExecStart=%s --service run --user\n", exe_path);
    } else {
        fprintf(f, "RuntimeDirectory=theflux\n");
        fprintf(f, "RuntimeDirectoryMode=0755\n");
        fprintf(f, "ExecStart=%s --service run\n", exe_path);
    }
    fprintf(f, "Restart=on-failure\n");
    fprintf(f, "RestartSec=2\n\n");
    fprintf(f, "[Install]\n");
    fprintf(f, "WantedBy=%s\n", eff_user ? "default.target" : "multi-user.target");
    fclose(f);

    printf("[+] Unit systemd gravada em: %s\n", unit_path);
    const char *sc = eff_user ? "systemctl --user" : "systemctl";
    char cmd[256];
    snprintf(cmd, sizeof(cmd), "%s daemon-reload && %s enable %s", sc, sc, FLUX_UNIT_NAME);
    int rc = system(cmd);
    if (rc != 0) {
        printf("[*] Nota: systemctl retornou %d (se systemd nao estiver ativo, use 'fluxvm --daemon').\n", rc);
    } else {
        printf("[+] Servico '%s' habilitado (%s). Inicie com: fluxvm --service start%s\n",
               FLUX_UNIT_NAME, eff_user ? "user" : "system", eff_user ? " --user" : "");
    }
    return 0;
}

int flux_service_uninstall(bool user_mode) {
    bool eff_user = resolve_user_mode(user_mode);
    char unit_path[512];
    if (!get_unit_path(eff_user, unit_path, sizeof(unit_path))) return 1;
    const char *sc = eff_user ? "systemctl --user" : "systemctl";
    char cmd[256];
    snprintf(cmd, sizeof(cmd), "%s stop %s 2>/dev/null; %s disable %s 2>/dev/null", sc, FLUX_UNIT_NAME, sc, FLUX_UNIT_NAME);
    (void)system(cmd);
    if (unlink(unit_path) != 0 && errno != ENOENT) {
        fprintf(stderr, "[-] Erro ao remover '%s': %s\n", unit_path, strerror(errno));
        return 1;
    }
    snprintf(cmd, sizeof(cmd), "%s daemon-reload 2>/dev/null", sc);
    (void)system(cmd);
    printf("[+] Servico systemd '%s' (%s) removido.\n", FLUX_UNIT_NAME, eff_user ? "user" : "system");
    return 0;
}

int flux_service_start(bool user_mode) {
    bool eff_user = resolve_user_mode(user_mode);
    char cmd[256];
    snprintf(cmd, sizeof(cmd), "%s start %s", eff_user ? "systemctl --user" : "systemctl", FLUX_UNIT_NAME);
    return system(cmd) == 0 ? 0 : 1;
}

int flux_service_stop(bool user_mode) {
    bool eff_user = resolve_user_mode(user_mode);
    char cmd[256];
    snprintf(cmd, sizeof(cmd), "%s stop %s 2>/dev/null", eff_user ? "systemctl --user" : "systemctl", FLUX_UNIT_NAME);
    if (system(cmd) == 0) return 0;
    return flux_ipc_shutdown(1500) == 0 ? 0 : 1;
}

int flux_service_status(bool user_mode) {
    bool active = (flux_service_is_active() != 0);
    char ep_u[256]; get_user_socket_path(ep_u, sizeof(ep_u));
    printf("Service        : %s\n", active ? "ACTIVE" : "INACTIVE");
    printf("User Socket    : %s\n", ep_u);
    printf("System Socket  : %s\n", FLUX_SYSTEM_SOCK_PATH);
    (void)user_mode;
    return active ? 0 : 1;
}

int flux_service_run(FluxV2ExecPathFn path_exec, FluxV2ExecBufFn buf_exec, bool user_mode) {
    g_PathExec = path_exec;
    g_BufExec = buf_exec;
    return run_unix_server(user_mode, true);
}

int flux_daemon_run(FluxV2ExecPathFn path_exec, FluxV2ExecBufFn buf_exec, int num_workers, bool user_mode) {
    (void)num_workers;
    g_PathExec = path_exec;
    g_BufExec = buf_exec;
    return run_unix_server(user_mode, false);
}

int flux_daemon_stop(void) {
    return flux_ipc_shutdown(1500);
}

/* ==============================================================================
 * Unix Domain Socket Client (Auto-detects $FLUX_FVM_SOCKET -> user -> system)
 * ============================================================================== */

static int try_connect_sock(const char *path) {
    if (!path || !*path) return -1;
    int fd = socket(AF_UNIX, SOCK_STREAM, 0);
    if (fd < 0) return -1;
    struct sockaddr_un addr;
    memset(&addr, 0, sizeof(addr));
    addr.sun_family = AF_UNIX;
    if (strlen(path) >= sizeof(addr.sun_path)) { close(fd); return -1; }
    snprintf(addr.sun_path, sizeof(addr.sun_path), "%s", path);
    if (connect(fd, (struct sockaddr *)&addr, sizeof(addr)) != 0) {
        close(fd);
        return -1;
    }
    return fd;
}

static int connect_active_socket(void) {
    const char *env_sock = getenv("FLUX_FVM_SOCKET");
    if (env_sock && env_sock[0] != '\0') {
        int fd = try_connect_sock(env_sock);
        if (fd >= 0) return fd;
    }
    char usock[256];
    get_user_socket_path(usock, sizeof(usock));
    int fd = try_connect_sock(usock);
    if (fd >= 0) return fd;
    return try_connect_sock(FLUX_SYSTEM_SOCK_PATH);
}

int flux_service_is_active(void) {
    int fd = connect_active_socket();
    if (fd >= 0) {
        close(fd);
        return 1;
    }
    return 0;
}

static int ipc_roundtrip(uint16_t opcode, const uint8_t *pay, size_t plen, FluxIpcResponse *resp, int timeout_ms) {
    (void)timeout_ms;
    if (resp) memset(resp, 0, sizeof(*resp));
    int fd = connect_active_socket();
    if (fd < 0) return -2;

    IpcReqHdr hdr;
    hdr.magic = FLUX_IPC_MAGIC;
    hdr.version = FLUX_IPC_VERSION;
    hdr.opcode = opcode;
    hdr.flags = 0;
    hdr.payload_len = (uint32_t)plen;

    if (!write_all_fd(fd, &hdr, sizeof(hdr)) || (plen > 0 && !write_all_fd(fd, pay, plen))) {
        close(fd);
        return -3;
    }

    IpcRespHdr rh;
    if (!read_all_fd(fd, &rh, sizeof(rh)) || rh.magic != FLUX_IPC_MAGIC) {
        close(fd);
        return -4;
    }

    char *sout = NULL, *serr = NULL;
    if (rh.stdout_len > 0) {
        sout = (char *)malloc(rh.stdout_len + 1);
        if (!sout || !read_all_fd(fd, sout, rh.stdout_len)) {
            free(sout); close(fd); return -4;
        }
        sout[rh.stdout_len] = '\0';
    }
    if (rh.stderr_len > 0) {
        serr = (char *)malloc(rh.stderr_len + 1);
        if (!serr || !read_all_fd(fd, serr, rh.stderr_len)) {
            free(sout); free(serr); close(fd); return -4;
        }
        serr[rh.stderr_len] = '\0';
    }
    close(fd);

    if (resp) {
        resp->exit_code    = rh.exit_code;
        resp->flags        = rh.flags;
        resp->elapsed_us   = rh.elapsed_us;
        resp->instructions = rh.instructions;
        resp->stdout_buf   = sout;
        resp->stdout_len   = rh.stdout_len;
        resp->stderr_buf   = serr;
        resp->stderr_len   = rh.stderr_len;
    } else {
        free(sout); free(serr);
    }
    return 0;
}

int flux_ipc_exec_path(const char *abs_path, const char *cwd, int argc, char **argv, const char *stdin_text, FluxIpcResponse *response, int timeout_ms) {
    if (!abs_path || !response) return -1;
    size_t plen = 0;
    uint8_t *pay = build_exec_payload(abs_path, strlen(abs_path), cwd, stdin_text, argc, argv, &plen);
    if (!pay) return -1;
    int rc = ipc_roundtrip(FLUX_IPC_OP_EXEC_PATH, pay, plen, response, timeout_ms);
    free(pay);
    return rc;
}

int flux_ipc_exec_buffer(const uint8_t *bc_bytes, size_t bc_len, const char *cwd, int argc, char **argv, const char *stdin_text, FluxIpcResponse *response, int timeout_ms) {
    if (!bc_bytes || bc_len == 0 || !response) return -1;
    size_t plen = 0;
    uint8_t *pay = build_exec_payload(bc_bytes, bc_len, cwd, stdin_text, argc, argv, &plen);
    if (!pay) return -1;
    int rc = ipc_roundtrip(FLUX_IPC_OP_EXEC_BUFFER, pay, plen, response, timeout_ms);
    free(pay);
    return rc;
}

int flux_ipc_ping(uint64_t *out_rtt_us, int timeout_ms) {
    uint64_t t0 = now_us_posix();
    FluxIpcResponse r;
    int rc = ipc_roundtrip(FLUX_IPC_OP_PING, NULL, 0, &r, timeout_ms);
    if (out_rtt_us) *out_rtt_us = now_us_posix() - t0;
    flux_ipc_response_free(&r);
    return rc;
}

int flux_ipc_stats(FluxIpcStats *out_stats, int timeout_ms) {
    if (!out_stats) return -1;
    FluxIpcResponse r;
    int rc = ipc_roundtrip(FLUX_IPC_OP_STATS, NULL, 0, &r, timeout_ms);
    if (rc == 0 && r.stdout_buf && r.stdout_len >= sizeof(FluxIpcStats)) {
        memcpy(out_stats, r.stdout_buf, sizeof(FluxIpcStats));
    } else if (rc == 0) {
        rc = -4;
    }
    flux_ipc_response_free(&r);
    return rc;
}

int flux_ipc_cache_clear(int timeout_ms) {
    FluxIpcResponse r;
    int rc = ipc_roundtrip(FLUX_IPC_OP_CACHE_CLEAR, NULL, 0, &r, timeout_ms);
    flux_ipc_response_free(&r);
    return rc;
}

int flux_ipc_shutdown(int timeout_ms) {
    FluxIpcResponse r;
    int rc = ipc_roundtrip(FLUX_IPC_OP_SHUTDOWN, NULL, 0, &r, timeout_ms);
    flux_ipc_response_free(&r);
    return rc;
}

void flux_ipc_response_free(FluxIpcResponse *resp) {
    if (!resp) return;
    free(resp->stdout_buf); resp->stdout_buf = NULL; resp->stdout_len = 0;
    free(resp->stderr_buf); resp->stderr_buf = NULL; resp->stderr_len = 0;
}

#endif /* !_WIN32 */
