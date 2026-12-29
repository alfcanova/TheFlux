/* ==============================================================================
 * TheFlux Fast Virtual Machine v2 (FVM v2) — Internal Engine & Intrinsics API
 * Header: runtime/fvm/fvm_internal.h
 * ============================================================================== */

#ifndef FVM_INTERNAL_H
#define FVM_INTERNAL_H

#include "fvm_bytecode_v2.h"
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Dynamic growable output buffer (used in IPC capture mode) */
typedef struct {
    char  *data;
    size_t len;
    size_t cap;
} FvmStrBuf;

/* Per-execution VM context (reusable across requests on worker thread) */
typedef struct FvmExecCtx {
    FvmModuleV2 *mod;
    bool         capture_io;
    FvmStrBuf    out_buf;
    FvmStrBuf    err_buf;
    const char  *stdin_text;
    size_t       stdin_len;
    size_t       stdin_pos;
    int          argc;
    char       **argv;
    int32_t      exit_code;
    bool         exited;
    uint64_t     instructions;
} FvmExecCtx;

/* Outcome wrapper (stored in FvmVal.as.ptr when tag == FVM_VT_OUTCOME) */
typedef struct {
    FvmVal val;
    uint8_t is_fail;   /* 0 = nice, 1 = fail */
    char   *msg;       /* owned or static string */
} FvmOutcome;

/* Range wrapper (stored in FvmVal.as.ptr when tag == FVM_VT_RANGE) */
typedef struct {
    int64_t start;
    int64_t end;
    uint8_t has_start;
    uint8_t has_end;
} FvmRange;

/* String Buffer helpers */
void fvm_sb_append(FvmStrBuf *sb, const char *s, size_t n);
void fvm_sb_append_cstr(FvmStrBuf *sb, const char *s);
void fvm_sb_free(FvmStrBuf *sb);

/* Execution context I/O */
void fvm_ctx_print(FvmExecCtx *ctx, const char *s, size_t len, bool newline);
void fvm_ctx_print_err(FvmExecCtx *ctx, const char *s, size_t len, bool newline);
char *fvm_ctx_readline(FvmExecCtx *ctx);

/* Value conversion & formatting helpers (1-to-1 with libfluxrt ABI) */
FvmVal fvm_val_nil(void);
FvmVal fvm_val_bool(bool b);
FvmVal fvm_val_int(int64_t v);
FvmVal fvm_val_float(double v);
FvmVal fvm_val_str_owned(char *s);
FvmVal fvm_val_str_dup(const char *s);
FvmVal fvm_val_unwrap(FvmVal v);

int64_t fvm_val_to_i64(FvmVal v);
double  fvm_val_to_f64(FvmVal v);
bool    fvm_val_to_bool(FvmVal v);
void   *fvm_val_to_ptr(FvmVal v);
char   *fvm_val_format(FvmVal v);

int64_t fvm_val_to_rt_raw(FvmVal v, int64_t *out_tag);
FvmVal  fvm_val_from_rt_raw(int64_t tag, int64_t raw);

/* Intrinsic dispatch */
FvmVal fvm_intrinsic_call(FvmExecCtx *ctx, uint32_t id, const FvmVal *args, uint8_t argc);
FvmVal fvm_intrinsic_call_by_name(FvmExecCtx *ctx, const char *name, const FvmVal *args, uint8_t argc);

#ifdef __cplusplus
}
#endif

#endif /* FVM_INTERNAL_H */
