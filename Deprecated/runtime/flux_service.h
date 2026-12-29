/* ==============================================================================
 * TheFlux FVM v2 — Cross-Platform Resident Service & Binary IPC v2 Bridge
 * Header: runtime/flux_service.h
 *
 * Platforms:
 *   - Windows: SCM Service ("TheFluxFvmService") + Named Pipe (\\.\pipe\theflux_fvm)
 *   - Linux:   systemd (root system & --user) + Unix Domain Socket
 *              (/run/theflux/fvm.sock | $XDG_RUNTIME_DIR/theflux_fvm.sock)
 * ============================================================================== */

#ifndef FLUX_SERVICE_H
#define FLUX_SERVICE_H

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

#define FLUX_IPC_MAGIC     0x494D5646u /* 'FVMI' little-endian */
#define FLUX_IPC_VERSION   2u

#ifdef _WIN32
#define FLUX_PIPE_NAME_W       L"\\\\.\\pipe\\theflux_fvm"
#define FLUX_PIPE_NAME_A       "\\\\.\\pipe\\theflux_fvm"
#define FLUX_SERVICE_NAME_W    L"TheFluxFvmService"
#define FLUX_SERVICE_DISPLAY_W L"TheFlux Virtual Machine v2 Service"
#endif

/* Binary IPC v2 Request Opcodes */
typedef enum {
    FLUX_IPC_OP_EXEC_PATH   = 1, /* Zero-copy path + cwd + argv + stdin -> LRU cache hit */
    FLUX_IPC_OP_EXEC_BUFFER = 2, /* Raw FLXB v2 binary buffer + cwd + argv + stdin */
    FLUX_IPC_OP_PING        = 3, /* Liveness & RTT probe */
    FLUX_IPC_OP_STATS       = 4, /* Service telemetry & cache stats */
    FLUX_IPC_OP_CACHE_CLEAR = 5, /* Flush LRU module cache */
    FLUX_IPC_OP_SHUTDOWN    = 6  /* Graceful daemon stop */
} FluxIpcOp;

/* Execution Response */
typedef struct {
    int32_t  exit_code;
    uint32_t flags;         /* bit 0: cache_hit */
    uint64_t elapsed_us;
    uint64_t instructions;
    char    *stdout_buf;
    size_t   stdout_len;
    char    *stderr_buf;
    size_t   stderr_len;
} FluxIpcResponse;

/* Service Telemetry Snapshot */
typedef struct {
    uint64_t uptime_sec;
    uint64_t total_requests;
    uint64_t cache_hits;
    uint64_t cache_misses;
    uint32_t cached_modules;
    uint32_t active_workers;
    uint32_t pid;
    uint32_t is_system_service;
} FluxIpcStats;

/* Server Execution Callbacks (registered by fvm_main.c) */
typedef int (*FluxV2ExecPathFn)(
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
);

typedef int (*FluxV2ExecBufFn)(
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
);

/* Service Management (Windows SCM / Linux systemd root & user) */
int flux_service_install(const char *exe_path, bool user_mode);
int flux_service_uninstall(bool user_mode);
int flux_service_start(bool user_mode);
int flux_service_stop(bool user_mode);
int flux_service_status(bool user_mode);
int flux_service_run(FluxV2ExecPathFn path_exec, FluxV2ExecBufFn buf_exec, bool user_mode);
int flux_service_is_active(void);
void flux_service_get_endpoint(char *buf, size_t buf_sz, bool user_mode);

/* Daemon Mode (foreground/background IPC server without SCM/root) */
int flux_daemon_run(FluxV2ExecPathFn path_exec, FluxV2ExecBufFn buf_exec, int num_workers, bool user_mode);
int flux_daemon_stop(void);

/* Binary IPC v2 Client API */
int flux_ipc_exec_path(
    const char *abs_path,
    const char *cwd,
    int argc,
    char **argv,
    const char *stdin_text,
    FluxIpcResponse *response,
    int timeout_ms
);

int flux_ipc_exec_buffer(
    const uint8_t *bc_bytes,
    size_t bc_len,
    const char *cwd,
    int argc,
    char **argv,
    const char *stdin_text,
    FluxIpcResponse *response,
    int timeout_ms
);

int flux_ipc_ping(uint64_t *out_rtt_us, int timeout_ms);
int flux_ipc_stats(FluxIpcStats *out_stats, int timeout_ms);
int flux_ipc_cache_clear(int timeout_ms);
int flux_ipc_shutdown(int timeout_ms);

void flux_ipc_response_free(FluxIpcResponse *resp);

#ifdef __cplusplus
}
#endif

#endif /* FLUX_SERVICE_H */
