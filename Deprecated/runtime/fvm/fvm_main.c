/* ==============================================================================
 * TheFlux Fast Virtual Machine v2 (FVM v2) — Unified Standalone & Service CLI
 * Source: runtime/fvm/fvm_main.c
 *
 * Behavior:
 *   fluxvm <app.fvmbc> [args...]        Auto-detects active service:
 *                                         - Active   -> executes via IPC (LRU cache)
 *                                         - Inactive -> executes locally standalone
 *   fluxvm --local <app.fvmbc> [args]   Forces local standalone execution
 *   fluxvm --inject <app.fvmbc> [args]  Explicit IPC injection (fails if inactive)
 *   fluxvm --daemon [--user]            Runs resident IPC daemon
 *   fluxvm --service <action> [--user]  Manages Windows SCM / Linux systemd (root & user)
 *   fluxvm --status | --ping            Service liveness & RTT
 *   fluxvm --stats                      Live cache & request telemetry
 *   fluxvm --cache-clear | --stop       Cache flush / graceful daemon stop
 *   fluxvm --bench <app.fvmbc> [-n N]   Latency benchmark (service or --local)
 * ============================================================================== */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdbool.h>

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <direct.h>
#include <io.h>
#define fvm_isatty(fd) _isatty(fd)
#else
#include <unistd.h>
#include <limits.h>
#include <time.h>
#define fvm_isatty(fd) isatty(fd)
#endif

#include "fvm_bytecode_v2.h"
#include "../flux_service.h"

extern void flux_runtime_init_args(int argc, char **argv);

static uint64_t bench_now_us(void) {
#ifdef _WIN32
    static LARGE_INTEGER freq = {0};
    if (freq.QuadPart == 0) QueryPerformanceFrequency(&freq);
    LARGE_INTEGER now;
    QueryPerformanceCounter(&now);
    return (uint64_t)((now.QuadPart * 1000000ULL) / (uint64_t)freq.QuadPart);
#else
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000ULL + (uint64_t)(ts.tv_nsec / 1000ULL);
#endif
}

static void get_abs_path(const char *in, char *out, size_t out_sz) {
#ifdef _WIN32
    if (!_fullpath(out, in, out_sz)) snprintf(out, out_sz, "%s", in);
#else
    char tmp[PATH_MAX];
    if (realpath(in, tmp)) snprintf(out, out_sz, "%s", tmp);
    else snprintf(out, out_sz, "%s", in);
#endif
}

static void get_cur_dir(char *out, size_t out_sz) {
#ifdef _WIN32
    if (!_getcwd(out, (int)out_sz)) out[0] = '\0';
#else
    if (!getcwd(out, out_sz)) out[0] = '\0';
#endif
}

static void get_self_exe(char *out, size_t out_sz, const char *argv0) {
#ifdef _WIN32
    DWORD n = GetModuleFileNameA(NULL, out, (DWORD)out_sz);
    if (n == 0 || n >= out_sz) get_abs_path(argv0, out, out_sz);
#else
    ssize_t n = readlink("/proc/self/exe", out, out_sz - 1);
    if (n > 0) { out[n] = '\0'; }
    else { get_abs_path(argv0, out, out_sz); }
#endif
}

/* ==============================================================================
 * Resident Service Execution Callbacks (LRU Cached)
 * ============================================================================== */

static int server_exec_path_cb(
    const char *abs_path,
    const char *cwd,
    int argc,
    char **argv,
    const char *stdin_text,
    bool *out_cache_hit,
    uint64_t *out_insns,
    char **out_stdout,
    size_t *out_stdout_len,
    char **out_stderr,
    size_t *out_stderr_len
) {
    (void)cwd;
    char err[512] = {0};
    FvmModuleV2 *mod = fvm_cache_get_or_load_file(abs_path, out_cache_hit, err, sizeof(err));
    if (!mod) {
        size_t elen = strlen(err);
        *out_stderr = (char *)malloc(elen + 16);
        if (*out_stderr) {
            snprintf(*out_stderr, elen + 16, "[FVM] %s\n", err);
            *out_stderr_len = strlen(*out_stderr);
        }
        return 1;
    }

    FvmExecResult res;
    int rc = fvm_v2_execute_module(mod, stdin_text, argc, argv, true, &res);
    fvm_module_release(mod);

    if (out_insns) *out_insns = res.instructions;
    *out_stdout = res.stdout_buf;
    *out_stdout_len = res.stdout_len;
    *out_stderr = res.stderr_buf;
    *out_stderr_len = res.stderr_len;
    return rc;
}

static int server_exec_buf_cb(
    const uint8_t *bc_bytes,
    size_t bc_len,
    const char *cwd,
    int argc,
    char **argv,
    const char *stdin_text,
    bool *out_cache_hit,
    uint64_t *out_insns,
    char **out_stdout,
    size_t *out_stdout_len,
    char **out_stderr,
    size_t *out_stderr_len
) {
    (void)cwd;
    char err[512] = {0};
    FvmModuleV2 *mod = fvm_cache_get_or_load_bytes(bc_bytes, bc_len, out_cache_hit, err, sizeof(err));
    if (!mod) {
        size_t elen = strlen(err);
        *out_stderr = (char *)malloc(elen + 16);
        if (*out_stderr) {
            snprintf(*out_stderr, elen + 16, "[FVM] %s\n", err);
            *out_stderr_len = strlen(*out_stderr);
        }
        return 1;
    }

    FvmExecResult res;
    int rc = fvm_v2_execute_module(mod, stdin_text, argc, argv, true, &res);
    fvm_module_release(mod);

    if (out_insns) *out_insns = res.instructions;
    *out_stdout = res.stdout_buf;
    *out_stdout_len = res.stdout_len;
    *out_stderr = res.stderr_buf;
    *out_stderr_len = res.stderr_len;
    return rc;
}

/* ==============================================================================
 * Local Standalone Execution
 * ============================================================================== */

static int run_local_file(const char *path, const char *stdin_text, int pargc, char **pargv, bool quiet, uint64_t *out_us) {
    uint64_t t0 = bench_now_us();
    char err[512] = {0};
    FvmModuleV2 *mod = fvm_module_load_file(path, err, sizeof(err));
    if (!mod) {
        fprintf(stderr, "[FVM] Error: %s\n", err);
        return 1;
    }
    FvmExecResult res;
    int rc = fvm_v2_execute_module(mod, stdin_text, pargc, pargv, quiet, &res);
    fvm_module_release(mod);
    fvm_exec_result_free(&res);
    if (out_us) *out_us = bench_now_us() - t0;
    return rc;
}

static char *read_piped_stdin_if_any(void) {
    if (fvm_isatty(0)) return NULL;
    size_t cap = 4096, len = 0;
    char *buf = (char *)malloc(cap);
    if (!buf) return NULL;
    for (;;) {
        if (len + 1024 >= cap) {
            if (cap >= 16u * 1024u * 1024u) break;
            cap *= 2;
            char *nb = (char *)realloc(buf, cap);
            if (!nb) { free(buf); return NULL; }
            buf = nb;
        }
        size_t n = fread(buf + len, 1, cap - len - 1, stdin);
        if (n == 0) break;
        len += n;
    }
    if (len == 0) { free(buf); return NULL; }
    buf[len] = '\0';
    return buf;
}

static int run_ipc_file(const char *path, const char *stdin_text, int pargc, char **pargv, bool quiet, bool *out_hit, uint64_t *out_us) {
    uint64_t t0 = bench_now_us();
    char abs_p[1024], cwd[1024];
    get_abs_path(path, abs_p, sizeof(abs_p));
    get_cur_dir(cwd, sizeof(cwd));

    char *piped = NULL;
    if (!stdin_text && !quiet) {
        piped = read_piped_stdin_if_any();
        if (piped) stdin_text = piped;
    }

    FluxIpcResponse resp;
    int rc = flux_ipc_exec_path(abs_p, cwd, pargc, pargv, stdin_text, &resp, 5000);
    free(piped);
    if (rc != 0) return -2;

    if (!quiet) {
        if (resp.stdout_buf && resp.stdout_len > 0) fwrite(resp.stdout_buf, 1, resp.stdout_len, stdout);
        if (resp.stderr_buf && resp.stderr_len > 0) fwrite(resp.stderr_buf, 1, resp.stderr_len, stderr);
        fflush(stdout);
        fflush(stderr);
    }
    if (out_hit) *out_hit = (resp.flags & 1u) != 0;
    if (out_us) *out_us = bench_now_us() - t0;
    int exit_code = resp.exit_code;
    flux_ipc_response_free(&resp);
    return exit_code;
}

static int cmp_u64(const void *a, const void *b) {
    uint64_t va = *(const uint64_t *)a;
    uint64_t vb = *(const uint64_t *)b;
    return (va < vb) ? -1 : (va > vb ? 1 : 0);
}

static void print_usage(void) {
    printf("TheFlux Fast Virtual Machine v2 (fluxvm) — v1.1.0\n");
    printf("Format: FLXB v2 (Register-Based Binary Bytecode)\n\n");
    printf("Usage:\n");
    printf("  fluxvm <file.fvmbc> [args...]        Execute (auto-detects resident service; local fallback)\n");
    printf("  fluxvm --local <file.fvmbc> [args]   Force standalone local execution (bypass service)\n");
    printf("  fluxvm --inject <file.fvmbc> [args]  Force IPC injection into active resident service\n");
    printf("  fluxvm --daemon [--user]             Run resident IPC daemon (zero-install mode)\n");
    printf("  fluxvm --service <action> [--user]   Manage OS service (Windows SCM / Linux systemd):\n");
    printf("                                         install | uninstall | start | stop | status | run\n");
    printf("  fluxvm --status | --ping             Check resident service liveness and IPC RTT\n");
    printf("  fluxvm --stats                       Show live daemon telemetry and LRU cache metrics\n");
    printf("  fluxvm --cache-clear                 Flush resident LRU module cache\n");
    printf("  fluxvm --stop                        Gracefully stop running daemon/service\n");
    printf("  fluxvm --bench <file.fvmbc> [-n N]   Run N-iteration execution latency benchmark\n");
    printf("  fluxvm --stdin <text> ...            Pass explicit stdin string to program\n");
    printf("  fluxvm --version | -v                Show FVM v2 version\n");
}

int main(int argc, char **argv) {
    flux_runtime_init_args(argc, argv);

    if (argc < 2) {
        print_usage();
        return 0;
    }

    bool flag_local = false;
    bool flag_inject = false;
    bool flag_daemon = false;
    bool flag_user = false;
    bool flag_bench = false;
    int  bench_iters = 100;
    const char *service_act = NULL;
    const char *stdin_text = NULL;
    const char *file_path = NULL;
    int prog_argc = 0;
    char **prog_argv = NULL;

    for (int i = 1; i < argc; i++) {
        const char *a = argv[i];
        if (!file_path) {
            if (strcmp(a, "--help") == 0 || strcmp(a, "-h") == 0) {
                print_usage();
                return 0;
            }
            if (strcmp(a, "--version") == 0 || strcmp(a, "-v") == 0) {
                printf("TheFlux FVM v2 (fluxvm) 1.1.0 [FLXB v2]\n");
                return 0;
            }
            if (strcmp(a, "--local") == 0) { flag_local = true; continue; }
            if (strcmp(a, "--inject") == 0) { flag_inject = true; continue; }
            if (strcmp(a, "--daemon") == 0) { flag_daemon = true; continue; }
            if (strcmp(a, "--user") == 0) { flag_user = true; continue; }
            if (strcmp(a, "--bench") == 0) { flag_bench = true; continue; }
            if (strcmp(a, "-n") == 0 && i + 1 < argc) { bench_iters = atoi(argv[++i]); if (bench_iters < 1) bench_iters = 1; continue; }
            if (strcmp(a, "--stdin") == 0 && i + 1 < argc) { stdin_text = argv[++i]; continue; }
            if (strcmp(a, "--service") == 0 && i + 1 < argc) { service_act = argv[++i]; continue; }

            if (strcmp(a, "--status") == 0 || strcmp(a, "--ping") == 0) {
                uint64_t rtt = 0;
                if (flux_ipc_ping(&rtt, 500) == 0) {
                    char ep[256]; flux_service_get_endpoint(ep, sizeof(ep), flag_user);
                    printf("[+] TheFlux FVM v2 Service: ACTIVE (RTT: %llu us)\n", (unsigned long long)rtt);
                    return 0;
                }
                printf("[-] TheFlux FVM v2 Service: INACTIVE\n");
                return 1;
            }
            if (strcmp(a, "--stats") == 0) {
                FluxIpcStats st;
                if (flux_ipc_stats(&st, 1000) != 0) {
                    fprintf(stderr, "[-] TheFlux FVM v2 Service nao esta ativo.\n");
                    return 1;
                }
                uint64_t total_lookups = st.cache_hits + st.cache_misses;
                double hit_rate = total_lookups > 0 ? (100.0 * (double)st.cache_hits / (double)total_lookups) : 0.0;
                printf("TheFlux FVM v2 Service — Telemetry\n");
                printf("  PID             : %u (%s)\n", st.pid, st.is_system_service ? "system" : "user");
                printf("  Uptime          : %llu s\n", (unsigned long long)st.uptime_sec);
                printf("  Total Requests  : %llu\n", (unsigned long long)st.total_requests);
                printf("  Active Workers  : %u\n", st.active_workers);
                printf("  Cached Modules  : %u\n", st.cached_modules);
                printf("  Cache Hits      : %llu (%.1f%%)\n", (unsigned long long)st.cache_hits, hit_rate);
                printf("  Cache Misses    : %llu\n", (unsigned long long)st.cache_misses);
                return 0;
            }
            if (strcmp(a, "--cache-clear") == 0) {
                if (flux_ipc_cache_clear(1000) == 0) {
                    printf("[+] Cache LRU de modulos limpo com sucesso.\n");
                    return 0;
                }
                fprintf(stderr, "[-] Servico FVM v2 nao esta ativo.\n");
                return 1;
            }
            if (strcmp(a, "--stop") == 0) {
                if (flux_daemon_stop() == 0) {
                    printf("[+] Sinal de encerramento enviado ao servico FVM v2.\n");
                    return 0;
                }
                fprintf(stderr, "[-] Nenhum daemon/servico FVM v2 ativo.\n");
                return 1;
            }
            if (a[0] != '-') {
                file_path = a;
                if (flag_bench) {
                    /* Allow -n <N> and --local after filename in benchmark mode */
                    for (int j = i + 1; j < argc; j++) {
                        if (strcmp(argv[j], "-n") == 0 && j + 1 < argc) {
                            bench_iters = atoi(argv[++j]);
                            if (bench_iters < 1) bench_iters = 1;
                        } else if (strcmp(argv[j], "--local") == 0) {
                            flag_local = true;
                        } else if (strcmp(argv[j], "--inject") == 0) {
                            flag_inject = true;
                        }
                    }
                } else {
                    prog_argc = argc - i - 1;
                    prog_argv = (prog_argc > 0) ? (argv + i + 1) : NULL;
                }
                break;
            }
        }
    }

    /* Service management actions */
    if (service_act) {
        char self_exe[1024];
        get_self_exe(self_exe, sizeof(self_exe), argv[0]);
        if (strcmp(service_act, "install") == 0)   return flux_service_install(self_exe, flag_user);
        if (strcmp(service_act, "uninstall") == 0) return flux_service_uninstall(flag_user);
        if (strcmp(service_act, "start") == 0)     return flux_service_start(flag_user);
        if (strcmp(service_act, "stop") == 0)      return flux_service_stop(flag_user);
        if (strcmp(service_act, "status") == 0)    return flux_service_status(flag_user);
        if (strcmp(service_act, "run") == 0)       return flux_service_run(server_exec_path_cb, server_exec_buf_cb, flag_user);
        fprintf(stderr, "[-] Acao de servico desconhecida: %s\n", service_act);
        return 1;
    }

    /* Resident daemon mode */
    if (flag_daemon) {
        return flux_daemon_run(server_exec_path_cb, server_exec_buf_cb, 0, flag_user);
    }

    if (!file_path) {
        fprintf(stderr, "[FVM] Error: no .fvmbc file specified.\n");
        return 1;
    }

    /* Benchmark mode */
    if (flag_bench) {
        bool use_service = !flag_local && (flag_inject || flux_service_is_active() != 0);
        uint64_t *samples = (uint64_t *)calloc((size_t)bench_iters, sizeof(uint64_t));
        uint64_t sum = 0;
        int hits = 0;
        for (int k = 0; k < bench_iters; k++) {
            uint64_t dt = 0;
            bool hit = false;
            int rc;
            if (use_service) {
                rc = run_ipc_file(file_path, stdin_text, prog_argc, prog_argv, true, &hit, &dt);
                if (rc == -2) {
                    fprintf(stderr, "[-] Falha IPC durante benchmark.\n");
                    free(samples);
                    return 1;
                }
                if (hit) hits++;
            } else {
                rc = run_local_file(file_path, stdin_text, prog_argc, prog_argv, true, &dt);
            }
            samples[k] = dt;
            sum += dt;
        }
        uint64_t cold_us = samples[0];
        qsort(samples, (size_t)bench_iters, sizeof(uint64_t), cmp_u64);
        uint64_t p50 = samples[bench_iters / 2];
        uint64_t p99 = samples[(bench_iters * 99) / 100];
        double avg = (double)sum / (double)bench_iters;
        double ops_s = avg > 0.0 ? (1000000.0 / avg) : 0.0;
        printf("FVM v2 Benchmark (%s) — %s\n", use_service ? "RESIDENT SERVICE IPC" : "LOCAL STANDALONE", file_path);
        printf("  Iterations : %d (cache hits: %d)\n", bench_iters, hits);
        printf("  Cold (1st) : %llu us\n", (unsigned long long)cold_us);
        printf("  Min / Avg  : %llu us / %.1f us\n", (unsigned long long)samples[0], avg);
        printf("  p50 / p99  : %llu us / %llu us\n", (unsigned long long)p50, (unsigned long long)p99);
        printf("  Throughput : %.1f execs/sec\n", ops_s);
        free(samples);
        return 0;
    }

    /* Explicit --inject mode */
    if (flag_inject) {
        int rc = run_ipc_file(file_path, stdin_text, prog_argc, prog_argv, false, NULL, NULL);
        if (rc == -2) {
            fprintf(stderr, "[-] Servico FVM v2 nao esta ativo. Inicie com 'fluxvm --daemon' ou 'fluxvm --service start'.\n");
            return 1;
        }
        return rc;
    }

    /* Automatic service detection (unless --local is set) */
    if (!flag_local && flux_service_is_active() != 0) {
        int rc = run_ipc_file(file_path, stdin_text, prog_argc, prog_argv, false, NULL, NULL);
        if (rc != -2) {
            return rc;
        }
        /* Fallback transparently to local execution if service stopped mid-flight */
    }

    return run_local_file(file_path, stdin_text, prog_argc, prog_argv, false, NULL);
}
