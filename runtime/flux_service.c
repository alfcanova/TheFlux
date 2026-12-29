/* ==============================================================================
 * TheFlux FVM v2 — Windows SCM Service & Named Pipe IPC v2 Implementation
 * Source: runtime/flux_service.c
 * ============================================================================== */

#ifdef _WIN32

#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <direct.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

#include "flux_service.h"
#include "fvm/fvm_bytecode_v2.h"

static SERVICE_STATUS        g_ServiceStatus;
static SERVICE_STATUS_HANDLE g_StatusHandle = NULL;
static HANDLE                g_StopEvent = NULL;
static FluxV2ExecPathFn      g_PathExec = NULL;
static FluxV2ExecBufFn       g_BufExec = NULL;
static volatile LONG         g_Running = 1;
static volatile LONG         g_ActiveWorkers = 0;
static volatile LONG64       g_TotalRequests = 0;
static uint64_t              g_StartTimeSec = 0;
static bool                  g_IsSystemService = false;
static CRITICAL_SECTION      g_CwdLock;
static bool                  g_CwdLockInit = false;

static uint64_t now_us_win(void) {
    static LARGE_INTEGER freq = {0};
    if (freq.QuadPart == 0) QueryPerformanceFrequency(&freq);
    LARGE_INTEGER now;
    QueryPerformanceCounter(&now);
    return (uint64_t)((now.QuadPart * 1000000ULL) / (uint64_t)freq.QuadPart);
}

static uint64_t now_sec_win(void) {
    return (uint64_t)(GetTickCount64() / 1000ULL);
}

static void init_locks(void) {
    if (!g_CwdLockInit) {
        InitializeCriticalSection(&g_CwdLock);
        g_CwdLockInit = true;
    }
}

static bool write_all_pipe(HANDLE h, const void *buf, size_t len) {
    const uint8_t *p = (const uint8_t *)buf;
    size_t sent = 0;
    while (sent < len) {
        DWORD chunk = (len - sent > 65536u) ? 65536u : (DWORD)(len - sent);
        DWORD wr = 0;
        if (!WriteFile(h, p + sent, chunk, &wr, NULL) || wr == 0) return false;
        sent += wr;
    }
    return true;
}

static bool read_all_pipe(HANDLE h, void *buf, size_t len) {
    uint8_t *p = (uint8_t *)buf;
    size_t got = 0;
    while (got < len) {
        DWORD chunk = (len - got > 65536u) ? 65536u : (DWORD)(len - got);
        DWORD rd = 0;
        if (!ReadFile(h, p + got, chunk, &rd, NULL) || rd == 0) return false;
        got += rd;
    }
    return true;
}

static void wake_pipe_listener(void) {
    HANDLE h = CreateFileW(FLUX_PIPE_NAME_W, GENERIC_READ | GENERIC_WRITE, 0, NULL, OPEN_EXISTING, 0, NULL);
    if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
}

/* ==============================================================================
 * Wire Framing (FVMI v2)
 * Request Header (16 bytes):
 *   [0]  uint32 magic   = FLUX_IPC_MAGIC ('FVMI')
 *   [4]  uint16 version = 2
 *   [6]  uint16 opcode  = FluxIpcOp
 *   [8]  uint32 flags
 *   [12] uint32 payload_len
 *
 * Response Header (32 bytes):
 *   [0]  uint32 magic        = FLUX_IPC_MAGIC
 *   [4]  int32  exit_code
 *   [8]  uint32 flags        (bit 0: cache_hit)
 *   [12] uint32 stdout_len
 *   [16] uint32 stderr_len
 *   [20] uint32 reserved
 *   [24] uint64 elapsed_us
 *   [32] uint64 instructions  -> total 40 bytes!
 * ============================================================================== */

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

static bool parse_exec_payload(
    const uint8_t *pay, size_t plen,
    const uint8_t **out_primary, uint32_t *out_primary_len,
    char **out_cwd,
    char **out_stdin,
    int *out_argc, char ***out_argv
) {
    /* Layout: [u32 primary_len][primary][u32 cwd_len][cwd][u32 stdin_len][stdin][u32 argc]([u32 alen][arg])* */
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
    const char *cwd,
    const char *stdin_text,
    int argc, char **argv,
    size_t *out_len
) {
    size_t cwd_len = cwd ? strlen(cwd) : 0;
    size_t st_len  = stdin_text ? strlen(stdin_text) : 0;
    size_t total = 4 + primary_len + 4 + cwd_len + 4 + st_len + 4;
    for (int i = 0; i < argc; i++) {
        total += 4 + (argv[i] ? strlen(argv[i]) : 0);
    }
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

static DWORD WINAPI ClientHandlerThread(LPVOID param) {
    HANDLE pipe = (HANDLE)param;
    InterlockedIncrement(&g_ActiveWorkers);

    IpcReqHdr hdr;
    if (!read_all_pipe(pipe, &hdr, sizeof(hdr)) ||
        hdr.magic != FLUX_IPC_MAGIC || hdr.version != FLUX_IPC_VERSION ||
        hdr.payload_len > 64u * 1024u * 1024u) {
        DisconnectNamedPipe(pipe);
        CloseHandle(pipe);
        InterlockedDecrement(&g_ActiveWorkers);
        return 0;
    }

    uint8_t *pay = NULL;
    if (hdr.payload_len > 0) {
        pay = (uint8_t *)malloc(hdr.payload_len + 1);
        if (!pay || !read_all_pipe(pipe, pay, hdr.payload_len)) {
            free(pay);
            DisconnectNamedPipe(pipe);
            CloseHandle(pipe);
            InterlockedDecrement(&g_ActiveWorkers);
            return 0;
        }
        pay[hdr.payload_len] = 0;
    }

    IpcRespHdr rh;
    memset(&rh, 0, sizeof(rh));
    rh.magic = FLUX_IPC_MAGIC;

    char *out_stdout = NULL; size_t out_stdout_len = 0;
    char *out_stderr = NULL; size_t out_stderr_len = 0;
    uint64_t t0 = now_us_win();

    if (hdr.opcode == FLUX_IPC_OP_PING) {
        rh.exit_code = 0;
    } else if (hdr.opcode == FLUX_IPC_OP_STATS) {
        FluxIpcStats st;
        memset(&st, 0, sizeof(st));
        uint64_t hits = 0, misses = 0; size_t entries = 0;
        fvm_cache_stats(&hits, &misses, &entries);
        st.uptime_sec = now_sec_win() - g_StartTimeSec;
        st.total_requests = (uint64_t)g_TotalRequests;
        st.cache_hits = hits;
        st.cache_misses = misses;
        st.cached_modules = (uint32_t)entries;
        st.active_workers = (uint32_t)g_ActiveWorkers;
        st.pid = (uint32_t)GetCurrentProcessId();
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
        InterlockedExchange(&g_Running, 0);
        if (g_StopEvent) SetEvent(g_StopEvent);
    } else if (hdr.opcode == FLUX_IPC_OP_EXEC_PATH || hdr.opcode == FLUX_IPC_OP_EXEC_BUFFER) {
        InterlockedIncrement64(&g_TotalRequests);
        const uint8_t *primary = NULL; uint32_t pr_len = 0;
        char *cwd = NULL; char *stdin_s = NULL; int argc = 0; char **argv = NULL;
        if (pay && parse_exec_payload(pay, hdr.payload_len, &primary, &pr_len, &cwd, &stdin_s, &argc, &argv)) {
            bool cache_hit = false;
            uint64_t insns = 0;
            int rc = 1;
            char prev_cwd[1024] = {0};
            bool changed_cwd = false;
            if (cwd && cwd[0] != '\0') {
                EnterCriticalSection(&g_CwdLock);
                if (_getcwd(prev_cwd, sizeof(prev_cwd) - 1) && _chdir(cwd) == 0) {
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
                if (changed_cwd && prev_cwd[0]) (void)_chdir(prev_cwd);
                LeaveCriticalSection(&g_CwdLock);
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

    rh.elapsed_us = now_us_win() - t0;
    rh.stdout_len = (uint32_t)out_stdout_len;
    rh.stderr_len = (uint32_t)out_stderr_len;

    write_all_pipe(pipe, &rh, sizeof(rh));
    if (out_stdout && out_stdout_len > 0) write_all_pipe(pipe, out_stdout, out_stdout_len);
    if (out_stderr && out_stderr_len > 0) write_all_pipe(pipe, out_stderr, out_stderr_len);

    FlushFileBuffers(pipe);
    DisconnectNamedPipe(pipe);
    CloseHandle(pipe);

    free(pay);
    free(out_stdout);
    free(out_stderr);
    InterlockedDecrement(&g_ActiveWorkers);

    if (hdr.opcode == FLUX_IPC_OP_SHUTDOWN) wake_pipe_listener();
    return 0;
}

static void PipeServerLoop(void) {
    init_locks();
    g_StartTimeSec = now_sec_win();
    fvm_cache_init(64);

    while (InterlockedCompareExchange(&g_Running, 1, 1) == 1) {
        HANDLE pipe = CreateNamedPipeW(
            FLUX_PIPE_NAME_W,
            PIPE_ACCESS_DUPLEX,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
            PIPE_UNLIMITED_INSTANCES,
            65536,
            65536,
            5000,
            NULL
        );
        if (pipe == INVALID_HANDLE_VALUE) {
            Sleep(50);
            continue;
        }
        BOOL ok = ConnectNamedPipe(pipe, NULL) ? TRUE : (GetLastError() == ERROR_PIPE_CONNECTED);
        if (ok && InterlockedCompareExchange(&g_Running, 1, 1) == 1) {
            HANDLE th = CreateThread(NULL, 0, ClientHandlerThread, (LPVOID)pipe, 0, NULL);
            if (th) {
                CloseHandle(th);
            } else {
                ClientHandlerThread((LPVOID)pipe);
            }
        } else {
            CloseHandle(pipe);
        }
    }
    fvm_cache_shutdown();
}

/* ==============================================================================
 * Windows SCM Service Lifecycle
 * ============================================================================== */

static wchar_t *utf8_to_wide(const char *s) {
    if (!s) return NULL;
    int n = MultiByteToWideChar(CP_UTF8, 0, s, -1, NULL, 0);
    if (n <= 0) return NULL;
    wchar_t *w = (wchar_t *)malloc((size_t)n * sizeof(wchar_t));
    if (!w) return NULL;
    MultiByteToWideChar(CP_UTF8, 0, s, -1, w, n);
    return w;
}

void flux_service_get_endpoint(char *buf, size_t buf_sz, bool user_mode) {
    (void)user_mode;
    snprintf(buf, buf_sz, "%s", FLUX_PIPE_NAME_A);
}

int flux_service_install(const char *exe_path, bool user_mode) {
    (void)user_mode;
    SC_HANDLE scm = OpenSCManagerW(NULL, NULL, SC_MANAGER_ALL_ACCESS);
    if (!scm) {
        fprintf(stderr, "[-] Erro ao abrir Windows SCM (execute como Administrador): %lu\n", GetLastError());
        return 1;
    }
    wchar_t *wexe = utf8_to_wide(exe_path);
    wchar_t cmd[MAX_PATH + 64];
    swprintf(cmd, MAX_PATH + 64, L"\"%s\" --service run", wexe ? wexe : L"fluxvm.exe");
    free(wexe);

    SC_HANDLE svc = CreateServiceW(
        scm, FLUX_SERVICE_NAME_W, FLUX_SERVICE_DISPLAY_W,
        SERVICE_ALL_ACCESS, SERVICE_WIN32_OWN_PROCESS,
        SERVICE_AUTO_START, SERVICE_ERROR_NORMAL,
        cmd, NULL, NULL, NULL, NULL, NULL
    );
    if (!svc) {
        DWORD err = GetLastError();
        if (err == ERROR_SERVICE_EXISTS) {
            printf("[*] Servico '%S' ja esta instalado.\n", FLUX_SERVICE_NAME_W);
            CloseServiceHandle(scm);
            return 0;
        }
        fprintf(stderr, "[-] Falha ao criar servico: %lu\n", err);
        CloseServiceHandle(scm);
        return 1;
    }
    SERVICE_DESCRIPTIONW desc;
    desc.lpDescription = L"TheFlux Fast Virtual Machine v2 Resident Service (FLXB v2 + Named Pipe IPC)";
    ChangeServiceConfig2W(svc, SERVICE_CONFIG_DESCRIPTION, &desc);
    CloseServiceHandle(svc);
    CloseServiceHandle(scm);
    printf("[+] Servico Windows '%S' instalado com sucesso!\n", FLUX_SERVICE_NAME_W);
    return 0;
}

int flux_service_uninstall(bool user_mode) {
    (void)user_mode;
    SC_HANDLE scm = OpenSCManagerW(NULL, NULL, SC_MANAGER_ALL_ACCESS);
    if (!scm) { fprintf(stderr, "[-] Erro ao abrir SCM (requer Administrador): %lu\n", GetLastError()); return 1; }
    SC_HANDLE svc = OpenServiceW(scm, FLUX_SERVICE_NAME_W, SERVICE_STOP | DELETE);
    if (!svc) { fprintf(stderr, "[-] Servico nao encontrado.\n"); CloseServiceHandle(scm); return 1; }
    SERVICE_STATUS st;
    ControlService(svc, SERVICE_CONTROL_STOP, &st);
    int rc = DeleteService(svc) ? 0 : 1;
    CloseServiceHandle(svc);
    CloseServiceHandle(scm);
    if (rc == 0) printf("[+] Servico Windows removido com sucesso.\n");
    else fprintf(stderr, "[-] Falha ao remover servico.\n");
    return rc;
}

int flux_service_start(bool user_mode) {
    (void)user_mode;
    SC_HANDLE scm = OpenSCManagerW(NULL, NULL, SC_MANAGER_ALL_ACCESS);
    if (!scm) { fprintf(stderr, "[-] Erro ao abrir SCM: %lu\n", GetLastError()); return 1; }
    SC_HANDLE svc = OpenServiceW(scm, FLUX_SERVICE_NAME_W, SERVICE_START);
    if (!svc) { fprintf(stderr, "[-] Servico nao encontrado.\n"); CloseServiceHandle(scm); return 1; }
    int rc = 0;
    if (!StartServiceW(svc, 0, NULL)) {
        if (GetLastError() == ERROR_SERVICE_ALREADY_RUNNING) printf("[*] Servico ja esta em execucao.\n");
        else { fprintf(stderr, "[-] Falha ao iniciar servico: %lu\n", GetLastError()); rc = 1; }
    } else {
        printf("[+] Servico Windows iniciado.\n");
    }
    CloseServiceHandle(svc);
    CloseServiceHandle(scm);
    return rc;
}

int flux_service_stop(bool user_mode) {
    (void)user_mode;
    SC_HANDLE scm = OpenSCManagerW(NULL, NULL, SC_MANAGER_ALL_ACCESS);
    if (!scm) return flux_ipc_shutdown(1000) == 0 ? 0 : 1;
    SC_HANDLE svc = OpenServiceW(scm, FLUX_SERVICE_NAME_W, SERVICE_STOP);
    if (!svc) { CloseServiceHandle(scm); return flux_ipc_shutdown(1000) == 0 ? 0 : 1; }
    SERVICE_STATUS st;
    int rc = ControlService(svc, SERVICE_CONTROL_STOP, &st) ? 0 : 1;
    CloseServiceHandle(svc);
    CloseServiceHandle(scm);
    if (rc == 0) printf("[+] Servico Windows parado.\n");
    return rc;
}

int flux_service_status(bool user_mode) {
    (void)user_mode;
    int active = flux_service_is_active();
    printf("Service  : %s\n", active ? "ACTIVE" : "INACTIVE");
    printf("Endpoint : %s\n", FLUX_PIPE_NAME_A);
    return active ? 0 : 1;
}

int flux_service_is_active(void) {
    if (WaitNamedPipeW(FLUX_PIPE_NAME_W, 25)) return 1;
    return 0;
}

static VOID ReportServiceStatus(DWORD cur, DWORD exitCode, DWORD waitHint) {
    static DWORD cp = 1;
    g_ServiceStatus.dwCurrentState = cur;
    g_ServiceStatus.dwWin32ExitCode = exitCode;
    g_ServiceStatus.dwWaitHint = waitHint;
    g_ServiceStatus.dwControlsAccepted = (cur == SERVICE_START_PENDING) ? 0 : (SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_SHUTDOWN);
    g_ServiceStatus.dwCheckPoint = (cur == SERVICE_RUNNING || cur == SERVICE_STOPPED) ? 0 : cp++;
    SetServiceStatus(g_StatusHandle, &g_ServiceStatus);
}

static DWORD WINAPI ServiceCtrlHandler(DWORD ctrl, DWORD ev, LPVOID ed, LPVOID ctx) {
    (void)ev; (void)ed; (void)ctx;
    if (ctrl == SERVICE_CONTROL_STOP || ctrl == SERVICE_CONTROL_SHUTDOWN) {
        ReportServiceStatus(SERVICE_STOP_PENDING, NO_ERROR, 0);
        InterlockedExchange(&g_Running, 0);
        if (g_StopEvent) SetEvent(g_StopEvent);
        wake_pipe_listener();
        return NO_ERROR;
    }
    return NO_ERROR;
}

static VOID WINAPI ServiceMain(DWORD argc, LPWSTR *argv) {
    (void)argc; (void)argv;
    g_StatusHandle = RegisterServiceCtrlHandlerExW(FLUX_SERVICE_NAME_W, ServiceCtrlHandler, NULL);
    if (!g_StatusHandle) return;
    ZeroMemory(&g_ServiceStatus, sizeof(g_ServiceStatus));
    g_ServiceStatus.dwServiceType = SERVICE_WIN32_OWN_PROCESS;
    ReportServiceStatus(SERVICE_START_PENDING, NO_ERROR, 3000);
    g_StopEvent = CreateEventW(NULL, TRUE, FALSE, NULL);
    g_IsSystemService = true;
    InterlockedExchange(&g_Running, 1);
    ReportServiceStatus(SERVICE_RUNNING, NO_ERROR, 0);
    PipeServerLoop();
    ReportServiceStatus(SERVICE_STOPPED, NO_ERROR, 0);
    if (g_StopEvent) CloseHandle(g_StopEvent);
}

int flux_service_run(FluxV2ExecPathFn path_exec, FluxV2ExecBufFn buf_exec, bool user_mode) {
    (void)user_mode;
    g_PathExec = path_exec;
    g_BufExec = buf_exec;
    SERVICE_TABLE_ENTRYW tbl[] = {
        { (LPWSTR)FLUX_SERVICE_NAME_W, (LPSERVICE_MAIN_FUNCTIONW)ServiceMain },
        { NULL, NULL }
    };
    return StartServiceCtrlDispatcherW(tbl) ? 0 : 1;
}

static BOOL WINAPI ConsoleCtrlHandler(DWORD ev) {
    if (ev == CTRL_C_EVENT || ev == CTRL_BREAK_EVENT || ev == CTRL_CLOSE_EVENT) {
        InterlockedExchange(&g_Running, 0);
        wake_pipe_listener();
        return TRUE;
    }
    return FALSE;
}

int flux_daemon_run(FluxV2ExecPathFn path_exec, FluxV2ExecBufFn buf_exec, int num_workers, bool user_mode) {
    (void)num_workers; (void)user_mode;
    g_PathExec = path_exec;
    g_BufExec = buf_exec;
    g_IsSystemService = false;
    InterlockedExchange(&g_Running, 1);
    SetConsoleCtrlHandler(ConsoleCtrlHandler, TRUE);
    printf("[+] TheFlux FVM v2 Daemon ativo em %s (PID %lu)\n", FLUX_PIPE_NAME_A, (unsigned long)GetCurrentProcessId());
    printf("[*] Pressione Ctrl+C ou execute 'fluxvm --stop' para encerrar.\n");
    fflush(stdout);
    PipeServerLoop();
    return 0;
}

int flux_daemon_stop(void) {
    return flux_ipc_shutdown(1500);
}

/* ==============================================================================
 * Windows Named Pipe Client (FVMI v2)
 * ============================================================================== */

static int ipc_roundtrip(uint16_t opcode, const uint8_t *pay, size_t plen, FluxIpcResponse *resp, int timeout_ms) {
    if (resp) memset(resp, 0, sizeof(*resp));
    if (!WaitNamedPipeW(FLUX_PIPE_NAME_W, timeout_ms > 0 ? (DWORD)timeout_ms : 1000)) {
        return -2;
    }
    HANDLE pipe = CreateFileW(FLUX_PIPE_NAME_W, GENERIC_READ | GENERIC_WRITE, 0, NULL, OPEN_EXISTING, 0, NULL);
    if (pipe == INVALID_HANDLE_VALUE) return -2;

    IpcReqHdr hdr;
    hdr.magic = FLUX_IPC_MAGIC;
    hdr.version = FLUX_IPC_VERSION;
    hdr.opcode = opcode;
    hdr.flags = 0;
    hdr.payload_len = (uint32_t)plen;

    if (!write_all_pipe(pipe, &hdr, sizeof(hdr)) || (plen > 0 && !write_all_pipe(pipe, pay, plen))) {
        CloseHandle(pipe);
        return -3;
    }
    FlushFileBuffers(pipe);

    IpcRespHdr rh;
    if (!read_all_pipe(pipe, &rh, sizeof(rh)) || rh.magic != FLUX_IPC_MAGIC) {
        CloseHandle(pipe);
        return -4;
    }

    char *sout = NULL, *serr = NULL;
    if (rh.stdout_len > 0) {
        sout = (char *)malloc(rh.stdout_len + 1);
        if (!sout || !read_all_pipe(pipe, sout, rh.stdout_len)) {
            free(sout); CloseHandle(pipe); return -4;
        }
        sout[rh.stdout_len] = '\0';
    }
    if (rh.stderr_len > 0) {
        serr = (char *)malloc(rh.stderr_len + 1);
        if (!serr || !read_all_pipe(pipe, serr, rh.stderr_len)) {
            free(sout); free(serr); CloseHandle(pipe); return -4;
        }
        serr[rh.stderr_len] = '\0';
    }
    CloseHandle(pipe);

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
    uint64_t t0 = now_us_win();
    FluxIpcResponse r;
    int rc = ipc_roundtrip(FLUX_IPC_OP_PING, NULL, 0, &r, timeout_ms);
    if (out_rtt_us) *out_rtt_us = now_us_win() - t0;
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

#endif /* _WIN32 */
