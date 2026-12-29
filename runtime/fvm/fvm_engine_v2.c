/* ==============================================================================
 * TheFlux Fast Virtual Machine v2 (FVM v2) — High-Performance Register Engine
 * Source: runtime/fvm/fvm_engine_v2.c
 *
 * Features:
 *   - Direct Threaded Code (computed goto under Clang/GCC)
 *   - Fixed 8-byte register-based ISA (FvmInsnV2)
 *   - Flat contiguous register window stack & call frame stack
 *   - Native libfluxrt.a collection backing (zero marshaling overhead)
 *   - Reusable per-request stdout/stderr capture for resident daemon/service mode
 * ============================================================================== */

#include "fvm_internal.h"
#include "flux/types.h"
#include "flux/collections.h"
#include "flux/string.h"

typedef struct { double re; double im; } flux_complex_t;
extern flux_complex_t *flux_complex_create(double re, double im);
extern flux_complex_t *flux_complex_from_str(const char *s);
extern flux_complex_t *flux_complex_add(flux_complex_t *a, flux_complex_t *b);
extern flux_complex_t *flux_complex_sub(flux_complex_t *a, flux_complex_t *b);
extern flux_complex_t *flux_complex_mul(flux_complex_t *a, flux_complex_t *b);
extern flux_complex_t *flux_complex_mul_real(flux_complex_t *a, double re);
extern flux_complex_t *flux_complex_real_mul(double re, flux_complex_t *b);
extern flux_complex_t *flux_complex_add_real(double re, flux_complex_t *b);
extern flux_complex_t *flux_complex_real_add(flux_complex_t *a, double re);
extern flux_complex_t *flux_complex_neg(flux_complex_t *a);

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <ctype.h>

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#include <time.h>
#endif

/* External libfluxrt helpers */
extern void flux_set_last_tag(int64_t tag, int64_t val);
extern int64_t flux_get_last_tag(int64_t val);
extern int64_t flux_infer_tag(int64_t tag, int64_t val);
extern char *flux_float_to_str(double d);
extern void *flux_list_push_tagged(void *list, int64_t tag, int64_t val);
extern void *flux_list_extend(void *dst, void *src);
extern void *flux_list_to_set(void *l);
extern void *flux_set_to_list(void *s);
extern void *flux_list_to_map(void *l);
extern void flux_set_add_tagged(void *set, int64_t tag, int64_t val);
extern bool flux_map_contains_key(void *map, const char *key);
extern bool flux_val_equals(int64_t a, int64_t b);
extern char *flux_std_datetime_normalize(const char *s);
extern char *flux_std_datetime_to_iso(int64_t nanos);
extern double flux_cast_special_float(double val, int64_t type_id);

/* ==============================================================================
 * High-Resolution Monotonic Timer (microseconds)
 * ============================================================================== */

static uint64_t fvm_now_us(void) {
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

/* ==============================================================================
 * Dynamic String Buffer & Context I/O
 * ============================================================================== */

void fvm_sb_append(FvmStrBuf *sb, const char *s, size_t n) {
    if (!sb || !s || n == 0) return;
    if (sb->len + n + 1 > sb->cap) {
        size_t ncap = sb->cap ? sb->cap * 2 : 256;
        while (ncap < sb->len + n + 1) ncap *= 2;
        char *nb = (char *)realloc(sb->data, ncap);
        if (!nb) return;
        sb->data = nb;
        sb->cap = ncap;
    }
    memcpy(sb->data + sb->len, s, n);
    sb->len += n;
    sb->data[sb->len] = '\0';
}

void fvm_sb_append_cstr(FvmStrBuf *sb, const char *s) {
    if (s) fvm_sb_append(sb, s, strlen(s));
}

void fvm_sb_free(FvmStrBuf *sb) {
    if (!sb) return;
    free(sb->data);
    sb->data = NULL;
    sb->len = 0;
    sb->cap = 0;
}

void fvm_ctx_print(FvmExecCtx *ctx, const char *s, size_t len, bool newline) {
    if (!s) { s = ""; len = 0; }
    if (ctx && ctx->capture_io) {
        if (len > 0) fvm_sb_append(&ctx->out_buf, s, len);
        if (newline) fvm_sb_append(&ctx->out_buf, "\n", 1);
    } else {
        if (len > 0) fwrite(s, 1, len, stdout);
        if (newline) fputc('\n', stdout);
        fflush(stdout);
    }
}

void fvm_ctx_print_err(FvmExecCtx *ctx, const char *s, size_t len, bool newline) {
    if (!s) { s = ""; len = 0; }
    if (ctx && ctx->capture_io) {
        if (len > 0) fvm_sb_append(&ctx->err_buf, s, len);
        if (newline) fvm_sb_append(&ctx->err_buf, "\n", 1);
    } else {
        if (len > 0) fwrite(s, 1, len, stderr);
        if (newline) fputc('\n', stderr);
        fflush(stderr);
    }
}

char *fvm_ctx_readline(FvmExecCtx *ctx) {
    if (ctx && ctx->stdin_text) {
        if (ctx->stdin_pos >= ctx->stdin_len) return strdup("");
        size_t start = ctx->stdin_pos;
        size_t p = start;
        while (p < ctx->stdin_len && ctx->stdin_text[p] != '\n') p++;
        size_t end = p;
        if (end > start && ctx->stdin_text[end - 1] == '\r') end--;
        ctx->stdin_pos = (p < ctx->stdin_len) ? (p + 1) : p;
        size_t rlen = end - start;
        char *res = (char *)malloc(rlen + 1);
        if (!res) return strdup("");
        if (rlen > 0) memcpy(res, ctx->stdin_text + start, rlen);
        res[rlen] = '\0';
        return res;
    }
    char buf[4096];
    if (!fgets(buf, sizeof(buf), stdin)) return strdup("");
    size_t n = strlen(buf);
    while (n > 0 && (buf[n - 1] == '\n' || buf[n - 1] == '\r')) buf[--n] = '\0';
    return strdup(buf);
}

/* ==============================================================================
 * Value Constructors, Conversions & Formatting
 * ============================================================================== */

FvmVal fvm_val_nil(void) {
    FvmVal v; memset(&v, 0, sizeof(v));
    v.tag = FVM_VT_NIL;
    return v;
}

FvmVal fvm_val_bool(bool b) {
    FvmVal v; memset(&v, 0, sizeof(v));
    v.tag = FVM_VT_BOOL;
    v.as.i64 = b ? 1 : 0;
    return v;
}

FvmVal fvm_val_int(int64_t i) {
    FvmVal v; memset(&v, 0, sizeof(v));
    v.tag = FVM_VT_INT;
    v.as.i64 = i;
    return v;
}

FvmVal fvm_val_float(double d) {
    FvmVal v; memset(&v, 0, sizeof(v));
    v.tag = FVM_VT_FLOAT;
    v.as.f64 = d;
    return v;
}

FvmVal fvm_val_str_owned(char *s) {
    FvmVal v; memset(&v, 0, sizeof(v));
    v.tag = FVM_VT_STRING;
    v.as.ptr = s ? (void *)s : (void *)"";
    v.extra = (uint32_t)strlen((const char *)v.as.ptr);
    return v;
}

FvmVal fvm_val_str_dup(const char *s) {
    return fvm_val_str_owned(strdup(s ? s : ""));
}

FvmVal fvm_val_unwrap(FvmVal v) {
    if (v.tag == FVM_VT_OUTCOME && v.as.ptr) {
        return ((FvmOutcome *)v.as.ptr)->val;
    }
    return v;
}

static FvmVal make_outcome(FvmVal inner, uint8_t is_fail, const char *msg) {
    FvmOutcome *o = (FvmOutcome *)malloc(sizeof(FvmOutcome));
    if (!o) return inner;
    o->val = fvm_val_unwrap(inner);
    o->is_fail = is_fail;
    o->msg = strdup(msg ? msg : (is_fail ? "fail" : "ok"));
    FvmVal v; memset(&v, 0, sizeof(v));
    v.tag = FVM_VT_OUTCOME;
    v.as.ptr = o;
    return v;
}

int64_t fvm_val_to_i64(FvmVal v) {
    v = fvm_val_unwrap(v);
    switch (v.tag) {
        case FVM_VT_INT:
        case FVM_VT_BOOL:   return v.as.i64;
        case FVM_VT_FLOAT:  return (int64_t)v.as.f64;
        case FVM_VT_STRING: return v.as.ptr ? strtoll((const char *)v.as.ptr, NULL, 10) : 0;
        case FVM_VT_NIL:    return 0;
        default:            return (int64_t)(uintptr_t)v.as.ptr;
    }
}

double fvm_val_to_f64(FvmVal v) {
    v = fvm_val_unwrap(v);
    switch (v.tag) {
        case FVM_VT_FLOAT:  return v.as.f64;
        case FVM_VT_INT:
        case FVM_VT_BOOL:   return (double)v.as.i64;
        case FVM_VT_STRING: return v.as.ptr ? strtod((const char *)v.as.ptr, NULL) : 0.0;
        default:            return 0.0;
    }
}

bool fvm_val_to_bool(FvmVal v) {
    if (v.tag == FVM_VT_OUTCOME && v.as.ptr) {
        FvmOutcome *o = (FvmOutcome *)v.as.ptr;
        return fvm_val_to_bool(o->val);
    }
    switch (v.tag) {
        case FVM_VT_BOOL:
        case FVM_VT_INT:    return v.as.i64 != 0;
        case FVM_VT_FLOAT:  return v.as.f64 != 0.0;
        case FVM_VT_STRING: return v.as.ptr && ((const char *)v.as.ptr)[0] != '\0' && strcmp((const char *)v.as.ptr, "false") != 0;
        case FVM_VT_NIL:    return false;
        default:            return v.as.ptr != NULL;
    }
}

void *fvm_val_to_ptr(FvmVal v) {
    v = fvm_val_unwrap(v);
    switch (v.tag) {
        case FVM_VT_STRING:
        case FVM_VT_LIST:
        case FVM_VT_MAP:
        case FVM_VT_SET:
        case FVM_VT_STRUCT:
        case FVM_VT_COMPLEX:
        case FVM_VT_RANGE:  return v.as.ptr;
        case FVM_VT_INT:
        case FVM_VT_BOOL:   return (void *)(uintptr_t)v.as.i64;
        case FVM_VT_FLOAT: {
            int64_t bits = 0;
            memcpy(&bits, &v.as.f64, sizeof(bits));
            return (void *)(uintptr_t)bits;
        }
        default:            return NULL;
    }
}

int64_t fvm_val_to_rt_raw(FvmVal v, int64_t *out_tag) {
    v = fvm_val_unwrap(v);
    int64_t tag = 0;
    int64_t raw = 0;
    switch (v.tag) {
        case FVM_VT_NIL:     tag = 0; raw = 0; break;
        case FVM_VT_BOOL:    tag = 1; raw = v.as.i64 ? 1 : 0; break;
        case FVM_VT_INT:     tag = 2; raw = v.as.i64; break;
        case FVM_VT_FLOAT:   tag = 3; memcpy(&raw, &v.as.f64, sizeof(raw)); break;
        case FVM_VT_STRING:  tag = 4; raw = (int64_t)(uintptr_t)(v.as.ptr ? v.as.ptr : ""); break;
        case FVM_VT_LIST:    tag = 5; raw = (int64_t)(uintptr_t)v.as.ptr; break;
        case FVM_VT_MAP:     tag = 6; raw = (int64_t)(uintptr_t)v.as.ptr; break;
        case FVM_VT_SET:     tag = 7; raw = (int64_t)(uintptr_t)v.as.ptr; break;
        case FVM_VT_STRUCT:  tag = 6; raw = (int64_t)(uintptr_t)v.as.ptr; break;
        case FVM_VT_COMPLEX: {
            char *cs = flux_complex_to_str((flux_complex_t *)v.as.ptr);
            tag = 4;
            raw = (int64_t)(uintptr_t)(cs ? cs : "0 + 0i");
            break;
        }
        default:             tag = 0; raw = (int64_t)(uintptr_t)v.as.ptr; break;
    }
    if (out_tag) *out_tag = tag;
    return raw;
}

FvmVal fvm_val_from_rt_raw(int64_t tag, int64_t raw) {
    if (tag == 0 && raw != 0) {
        tag = flux_infer_tag(0, raw);
    }
    FvmVal v; memset(&v, 0, sizeof(v));
    switch (tag) {
        case 0:
            if (raw == 0) { v.tag = FVM_VT_NIL; return v; }
            v.tag = FVM_VT_INT; v.as.i64 = raw; return v;
        case 1:
            v.tag = FVM_VT_BOOL; v.as.i64 = raw ? 1 : 0; return v;
        case 2:
            v.tag = FVM_VT_INT; v.as.i64 = raw; return v;
        case 3:
            v.tag = FVM_VT_FLOAT; memcpy(&v.as.f64, &raw, sizeof(double)); return v;
        case 4: {
            const char *s = (const char *)(uintptr_t)raw;
            v.tag = FVM_VT_STRING;
            v.as.ptr = s ? (void *)s : (void *)"";
            v.extra = (uint32_t)strlen((const char *)v.as.ptr);
            return v;
        }
        case 5:
            v.tag = FVM_VT_LIST; v.as.ptr = (void *)(uintptr_t)raw; return v;
        case 6: {
            void *p = (void *)(uintptr_t)raw;
            if (p && flux_map_contains_key(p, "_struct_name")) {
                v.tag = FVM_VT_STRUCT;
            } else {
                v.tag = FVM_VT_MAP;
            }
            v.as.ptr = p;
            return v;
        }
        case 7:
            v.tag = FVM_VT_SET; v.as.ptr = (void *)(uintptr_t)raw; return v;
        default:
            v.tag = FVM_VT_INT; v.as.i64 = raw; return v;
    }
}

char *fvm_val_format(FvmVal v) {
    v = fvm_val_unwrap(v);
    switch (v.tag) {
        case FVM_VT_NIL:
            return strdup("None");
        case FVM_VT_BOOL:
            return strdup(v.as.i64 ? "true" : "false");
        case FVM_VT_INT: {
            char buf[32];
            snprintf(buf, sizeof(buf), "%lld", (long long)v.as.i64);
            return strdup(buf);
        }
        case FVM_VT_FLOAT: {
            char *s = flux_float_to_str(v.as.f64);
            return s ? s : strdup("0.0");
        }
        case FVM_VT_STRING:
            return strdup(v.as.ptr ? (const char *)v.as.ptr : "");
        case FVM_VT_LIST: {
            char *s = v.as.ptr ? flux_list_to_str(v.as.ptr) : strdup("[]");
            return s ? s : strdup("[]");
        }
        case FVM_VT_SET: {
            char *s = v.as.ptr ? flux_set_to_str(v.as.ptr) : strdup("{}");
            return s ? s : strdup("{}");
        }
        case FVM_VT_MAP:
        case FVM_VT_STRUCT: {
            char *s = v.as.ptr ? flux_map_to_str(v.as.ptr) : strdup("{}");
            return s ? s : strdup("{}");
        }
        case FVM_VT_COMPLEX: {
            char *s = v.as.ptr ? flux_complex_to_str((flux_complex_t *)v.as.ptr) : strdup("0 + 0i");
            return s ? s : strdup("0 + 0i");
        }
        case FVM_VT_RANGE: {
            FvmRange *rg = (FvmRange *)v.as.ptr;
            char buf[64];
            if (rg) snprintf(buf, sizeof(buf), "%lld..%lld", (long long)rg->start, (long long)rg->end);
            else snprintf(buf, sizeof(buf), "0..0");
            return strdup(buf);
        }
        default:
            return strdup("");
    }
}

/* ==============================================================================
 * Helpers for Arithmetic, Comparison, Collections, Indexing, Cast
 * ============================================================================== */

static bool fvm_vals_equal(FvmVal a, FvmVal b) {
    a = fvm_val_unwrap(a);
    b = fvm_val_unwrap(b);
    if (a.tag == FVM_VT_INT && b.tag == FVM_VT_INT) return a.as.i64 == b.as.i64;
    if (a.tag == FVM_VT_FLOAT && b.tag == FVM_VT_FLOAT) return a.as.f64 == b.as.f64;
    if (a.tag == FVM_VT_INT && b.tag == FVM_VT_FLOAT) return (double)a.as.i64 == b.as.f64;
    if (a.tag == FVM_VT_FLOAT && b.tag == FVM_VT_INT) return a.as.f64 == (double)b.as.i64;
    if (a.tag == FVM_VT_BOOL && b.tag == FVM_VT_BOOL) return (a.as.i64 != 0) == (b.as.i64 != 0);
    if (a.tag == FVM_VT_STRING && b.tag == FVM_VT_STRING) {
        const char *sa = a.as.ptr ? (const char *)a.as.ptr : "";
        const char *sb = b.as.ptr ? (const char *)b.as.ptr : "";
        return strcmp(sa, sb) == 0;
    }
    if (a.tag == FVM_VT_NIL && b.tag == FVM_VT_NIL) return true;
    if (a.tag == FVM_VT_COMPLEX && b.tag == FVM_VT_COMPLEX && a.as.ptr && b.as.ptr) {
        flux_complex_t *ca = (flux_complex_t *)a.as.ptr;
        flux_complex_t *cb = (flux_complex_t *)b.as.ptr;
        return ca->re == cb->re && ca->im == cb->im;
    }
    char *fa = fvm_val_format(a);
    char *fb = fvm_val_format(b);
    bool eq = (strcmp(fa, fb) == 0);
    free(fa);
    free(fb);
    return eq;
}

static int fvm_vals_cmp(FvmVal a, FvmVal b) {
    a = fvm_val_unwrap(a);
    b = fvm_val_unwrap(b);
    if (a.tag == FVM_VT_INT && b.tag == FVM_VT_INT) {
        return (a.as.i64 < b.as.i64) ? -1 : (a.as.i64 > b.as.i64 ? 1 : 0);
    }
    if (a.tag == FVM_VT_FLOAT || b.tag == FVM_VT_FLOAT) {
        double da = fvm_val_to_f64(a);
        double db = fvm_val_to_f64(b);
        return (da < db) ? -1 : (da > db ? 1 : 0);
    }
    if (a.tag == FVM_VT_STRING && b.tag == FVM_VT_STRING) {
        const char *sa = a.as.ptr ? (const char *)a.as.ptr : "";
        const char *sb = b.as.ptr ? (const char *)b.as.ptr : "";
        int c = strcmp(sa, sb);
        return (c < 0) ? -1 : (c > 0 ? 1 : 0);
    }
    int64_t ia = fvm_val_to_i64(a);
    int64_t ib = fvm_val_to_i64(b);
    return (ia < ib) ? -1 : (ia > ib ? 1 : 0);
}

static FvmVal fvm_add_slow(FvmVal a, FvmVal b) {
    a = fvm_val_unwrap(a);
    b = fvm_val_unwrap(b);
    if (a.tag == FVM_VT_STRING || b.tag == FVM_VT_STRING) {
        char *sa = fvm_val_format(a);
        char *sb = fvm_val_format(b);
        char *cat = flux_str_concat(sa, sb);
        free(sa);
        free(sb);
        return fvm_val_str_owned(cat ? cat : strdup(""));
    }
    if (a.tag == FVM_VT_COMPLEX || b.tag == FVM_VT_COMPLEX) {
        flux_complex_t *r = NULL;
        if (a.tag == FVM_VT_COMPLEX && b.tag == FVM_VT_COMPLEX) {
            r = flux_complex_add((flux_complex_t *)a.as.ptr, (flux_complex_t *)b.as.ptr);
        } else if (a.tag == FVM_VT_COMPLEX) {
            r = flux_complex_real_add((flux_complex_t *)a.as.ptr, fvm_val_to_f64(b));
        } else {
            r = flux_complex_add_real(fvm_val_to_f64(a), (flux_complex_t *)b.as.ptr);
        }
        FvmVal v; memset(&v, 0, sizeof(v));
        v.tag = FVM_VT_COMPLEX; v.as.ptr = r;
        return v;
    }
    if (a.tag == FVM_VT_FLOAT || b.tag == FVM_VT_FLOAT) {
        return fvm_val_float(fvm_val_to_f64(a) + fvm_val_to_f64(b));
    }
    if (a.tag == FVM_VT_LIST && b.tag == FVM_VT_LIST) {
        void *nl = flux_list_build(0, 0);
        if (a.as.ptr) flux_list_extend(nl, a.as.ptr);
        if (b.as.ptr) flux_list_extend(nl, b.as.ptr);
        FvmVal v; memset(&v, 0, sizeof(v));
        v.tag = FVM_VT_LIST; v.as.ptr = nl;
        return v;
    }
    return fvm_val_int(fvm_val_to_i64(a) + fvm_val_to_i64(b));
}

static FvmVal fvm_sub_slow(FvmVal a, FvmVal b) {
    a = fvm_val_unwrap(a);
    b = fvm_val_unwrap(b);
    if (a.tag == FVM_VT_COMPLEX || b.tag == FVM_VT_COMPLEX) {
        flux_complex_t *ca = (a.tag == FVM_VT_COMPLEX) ? (flux_complex_t *)a.as.ptr : flux_complex_create(fvm_val_to_f64(a), 0.0);
        flux_complex_t *cb = (b.tag == FVM_VT_COMPLEX) ? (flux_complex_t *)b.as.ptr : flux_complex_create(fvm_val_to_f64(b), 0.0);
        FvmVal v; memset(&v, 0, sizeof(v));
        v.tag = FVM_VT_COMPLEX; v.as.ptr = flux_complex_sub(ca, cb);
        return v;
    }
    if (a.tag == FVM_VT_FLOAT || b.tag == FVM_VT_FLOAT) {
        return fvm_val_float(fvm_val_to_f64(a) - fvm_val_to_f64(b));
    }
    return fvm_val_int(fvm_val_to_i64(a) - fvm_val_to_i64(b));
}

static FvmVal fvm_mul_slow(FvmVal a, FvmVal b) {
    a = fvm_val_unwrap(a);
    b = fvm_val_unwrap(b);
    if (a.tag == FVM_VT_COMPLEX || b.tag == FVM_VT_COMPLEX) {
        flux_complex_t *r = NULL;
        if (a.tag == FVM_VT_COMPLEX && b.tag == FVM_VT_COMPLEX) {
            r = flux_complex_mul((flux_complex_t *)a.as.ptr, (flux_complex_t *)b.as.ptr);
        } else if (a.tag == FVM_VT_COMPLEX) {
            r = flux_complex_mul_real((flux_complex_t *)a.as.ptr, fvm_val_to_f64(b));
        } else {
            r = flux_complex_real_mul(fvm_val_to_f64(a), (flux_complex_t *)b.as.ptr);
        }
        FvmVal v; memset(&v, 0, sizeof(v));
        v.tag = FVM_VT_COMPLEX; v.as.ptr = r;
        return v;
    }
    if (a.tag == FVM_VT_FLOAT || b.tag == FVM_VT_FLOAT) {
        return fvm_val_float(fvm_val_to_f64(a) * fvm_val_to_f64(b));
    }
    return fvm_val_int(fvm_val_to_i64(a) * fvm_val_to_i64(b));
}

static void *fvm_make_set(void) {
    void *p = flux_list_build(0, 0);
    if (p) {
        flux_simd_list_t *l = (flux_simd_list_t *)p;
        l->kind = 1;
    }
    return p;
}

static FvmVal fvm_do_in(FvmVal item, FvmVal coll) {
    item = fvm_val_unwrap(item);
    coll = fvm_val_unwrap(coll);
    if (coll.tag == FVM_VT_RANGE && coll.as.ptr) {
        /* Matches InterpBackend/LlvmBackend range membership parity */
        return fvm_val_bool(false);
    }
    if (coll.tag == FVM_VT_STRING) {
        const char *hay = coll.as.ptr ? (const char *)coll.as.ptr : "";
        char *ndl = fvm_val_format(item);
        bool ok = (strstr(hay, ndl) != NULL);
        free(ndl);
        return fvm_val_bool(ok);
    }
    if ((coll.tag == FVM_VT_MAP || coll.tag == FVM_VT_STRUCT) && coll.as.ptr) {
        char *ks = fvm_val_format(item);
        bool ok = flux_map_contains_key(coll.as.ptr, ks);
        free(ks);
        return fvm_val_bool(ok);
    }
    if ((coll.tag == FVM_VT_LIST || coll.tag == FVM_VT_SET) && coll.as.ptr) {
        flux_simd_list_t *l = (flux_simd_list_t *)coll.as.ptr;
        flux_simd_row_t *rows = (flux_simd_row_t *)(uintptr_t)l->data_ptr;
        if (rows) {
            for (int64_t i = 0; i < l->len; i++) {
                FvmVal el = fvm_val_from_rt_raw(rows[i].tag, rows[i].val);
                if (fvm_vals_equal(item, el)) return fvm_val_bool(true);
            }
        }
        return fvm_val_bool(false);
    }
    return fvm_val_bool(false);
}

static FvmVal fvm_do_get_slice(FvmVal obj, FvmVal s_val, FvmVal e_val);

static FvmVal fvm_do_get_index(FvmVal obj, FvmVal idx, bool is_coll_get) {
    obj = fvm_val_unwrap(obj);
    idx = fvm_val_unwrap(idx);
    if (idx.tag == FVM_VT_RANGE && idx.as.ptr) {
        FvmRange *rg = (FvmRange *)idx.as.ptr;
        FvmVal sv = rg->has_start ? fvm_val_int(rg->start) : fvm_val_nil();
        FvmVal ev = rg->has_end   ? fvm_val_int(rg->end)   : fvm_val_nil();
        return fvm_do_get_slice(obj, sv, ev);
    }
    if (obj.tag == FVM_VT_STRING) {
        const char *s = obj.as.ptr ? (const char *)obj.as.ptr : "";
        int64_t i = fvm_val_to_i64(idx);
        char *ch = flux_str_slice(s, i, i);
        return fvm_val_str_owned(ch ? ch : strdup(""));
    }
    if (obj.tag == FVM_VT_LIST || obj.tag == FVM_VT_SET) {
        if (!obj.as.ptr) return fvm_val_nil();
        int64_t i = fvm_val_to_i64(idx);
        flux_simd_list_t *l = (flux_simd_list_t *)obj.as.ptr;
        flux_simd_row_t *rows = (flux_simd_row_t *)(uintptr_t)l->data_ptr;
        if (rows && i >= 1 && i <= l->len) {
            return fvm_val_from_rt_raw(rows[i - 1].tag, rows[i - 1].val);
        }
        return fvm_val_nil();
    }
    if (obj.tag == FVM_VT_MAP || obj.tag == FVM_VT_STRUCT) {
        if (!obj.as.ptr) return fvm_val_nil();
        if (is_coll_get && idx.tag == FVM_VT_INT) {
            const char *k = flux_map_key_at(obj.as.ptr, idx.as.i64);
            return fvm_val_str_dup(k ? k : "");
        }
        char *ks = fvm_val_format(idx);
        int64_t raw = flux_map_get(obj.as.ptr, ks);
        int64_t lt = flux_get_last_tag(raw);
        free(ks);
        return fvm_val_from_rt_raw(lt, raw);
    }
    if (obj.tag == FVM_VT_RANGE && obj.as.ptr) {
        FvmRange *rg = (FvmRange *)obj.as.ptr;
        int64_t i = fvm_val_to_i64(idx);
        int64_t step = (rg->start <= rg->end) ? 1 : -1;
        return fvm_val_int(rg->start + (i - 1) * step);
    }
    return fvm_val_nil();
}

static FvmVal fvm_do_get_slice(FvmVal obj, FvmVal s_val, FvmVal e_val) {
    obj = fvm_val_unwrap(obj);
    int64_t start = (s_val.tag == FVM_VT_NIL) ? 1 : fvm_val_to_i64(s_val);
    if (obj.tag == FVM_VT_STRING) {
        const char *s = obj.as.ptr ? (const char *)obj.as.ptr : "";
        int64_t slen = flux_str_utf8_len(s);
        int64_t end = (e_val.tag == FVM_VT_NIL) ? slen : fvm_val_to_i64(e_val);
        if (end > slen) end = slen;
        if (start < 1 || end < start || start > slen) return fvm_val_str_dup("");
        char *sub = flux_str_slice(s, start, end);
        return fvm_val_str_owned(sub ? sub : strdup(""));
    }
    if (obj.tag == FVM_VT_LIST || obj.tag == FVM_VT_SET) {
        if (!obj.as.ptr) {
            FvmVal r; memset(&r, 0, sizeof(r));
            r.tag = FVM_VT_LIST; r.as.ptr = flux_list_build(0, 0);
            return r;
        }
        int64_t olen = flux_list_len_fast(obj.as.ptr);
        int64_t end = (e_val.tag == FVM_VT_NIL) ? olen : fvm_val_to_i64(e_val);
        void *sub = flux_list_slice(obj.as.ptr, start, end);
        FvmVal r; memset(&r, 0, sizeof(r));
        r.tag = FVM_VT_LIST; r.as.ptr = sub ? sub : flux_list_build(0, 0);
        return r;
    }
    return fvm_val_nil();
}

static FvmVal fvm_do_get_field(FvmVal obj, const char *fname) {
    if (!fname) return fvm_val_nil();
    if (obj.tag == FVM_VT_OUTCOME && obj.as.ptr) {
        FvmOutcome *o = (FvmOutcome *)obj.as.ptr;
        if (strcmp(fname, "sta") == 0) return fvm_val_str_dup(o->is_fail ? "fail" : "nice");
        if (strcmp(fname, "msg") == 0) return fvm_val_str_dup(o->msg ? o->msg : "ok");
        if (strcmp(fname, "val") == 0) return o->val;
        obj = o->val;
    } else {
        if (strcmp(fname, "sta") == 0 && obj.tag != FVM_VT_MAP && obj.tag != FVM_VT_STRUCT) {
            return fvm_val_str_dup("nice");
        }
        if (strcmp(fname, "msg") == 0 && obj.tag != FVM_VT_MAP && obj.tag != FVM_VT_STRUCT) {
            return fvm_val_str_dup("ok");
        }
        if (strcmp(fname, "val") == 0 && obj.tag != FVM_VT_MAP && obj.tag != FVM_VT_STRUCT) {
            return obj;
        }
    }
    if ((obj.tag == FVM_VT_STRUCT || obj.tag == FVM_VT_MAP) && obj.as.ptr) {
        if (flux_map_contains_key(obj.as.ptr, fname)) {
            int64_t raw = flux_map_get(obj.as.ptr, fname);
            int64_t lt = flux_get_last_tag(raw);
            return fvm_val_from_rt_raw(lt, raw);
        }
        if (strcmp(fname, "sta") == 0) return fvm_val_str_dup("nice");
        if (strcmp(fname, "msg") == 0) return fvm_val_str_dup("ok");
        if (strcmp(fname, "val") == 0) return obj;
        return fvm_val_nil();
    }
    if (strcmp(fname, "_struct_name") == 0 && obj.tag == FVM_VT_STRING) {
        return obj;
    }
    if (obj.tag == FVM_VT_COMPLEX && obj.as.ptr) {
        flux_complex_t *c = (flux_complex_t *)obj.as.ptr;
        if (strcmp(fname, "re") == 0 || strcmp(fname, "real") == 0) return fvm_val_float(c->re);
        if (strcmp(fname, "im") == 0 || strcmp(fname, "imag") == 0) return fvm_val_float(c->im);
    }
    return fvm_val_nil();
}

static double fvm_round_f16(double d) {
    float f = (float)d;
    uint32_t bits = 0;
    memcpy(&bits, &f, 4);
    uint32_t sign = (bits >> 16) & 0x8000u;
    int32_t  exp  = (int32_t)((bits >> 23) & 0xFFu) - 127 + 15;
    uint32_t mant = bits & 0x007FFFFFu;
    uint16_t h;
    if (((bits >> 23) & 0xFFu) == 0xFFu) {
        h = (uint16_t)(sign | 0x7C00u | (mant ? 0x0200u : 0u));
    } else if (exp <= 0) {
        if (exp < -10) {
            h = (uint16_t)sign;
        } else {
            mant |= 0x00800000u;
            int shift = 14 - exp;
            uint32_t half = 1u << (shift - 1);
            uint32_t round_bit = (mant & ((1u << shift) - 1u));
            uint32_t hmant = mant >> shift;
            if (round_bit > half || (round_bit == half && (hmant & 1u))) hmant++;
            h = (uint16_t)(sign | hmant);
        }
    } else if (exp >= 31) {
        h = (uint16_t)(sign | 0x7C00u);
    } else {
        uint32_t rem = mant & 0x1FFFu;
        uint32_t hmant = mant >> 13;
        if (rem > 0x1000u || (rem == 0x1000u && (hmant & 1u))) {
            hmant++;
            if (hmant == 0x0400u) { hmant = 0; exp++; }
        }
        if (exp >= 31) h = (uint16_t)(sign | 0x7C00u);
        else h = (uint16_t)(sign | ((uint32_t)exp << 10) | hmant);
    }
    /* Convert binary16 back to float32 -> double */
    uint32_t hs = ((uint32_t)(h & 0x8000u)) << 16;
    uint32_t he = (h >> 10) & 0x1Fu;
    uint32_t hm = h & 0x03FFu;
    uint32_t out_bits;
    if (he == 0) {
        if (hm == 0) {
            out_bits = hs;
        } else {
            int e = -14;
            while ((hm & 0x0400u) == 0) { hm <<= 1; e--; }
            hm &= 0x03FFu;
            out_bits = hs | ((uint32_t)(e + 127) << 23) | (hm << 13);
        }
    } else if (he == 31) {
        out_bits = hs | 0x7F800000u | (hm << 13);
    } else {
        out_bits = hs | ((he - 15 + 127) << 23) | (hm << 13);
    }
    float out_f = 0.0f;
    memcpy(&out_f, &out_bits, 4);
    return (double)out_f;
}

static FvmVal fvm_do_cast(FvmVal src, const char *ty) {
    src = fvm_val_unwrap(src);
    if (!ty || !*ty) return src;
    if (strcmp(ty, "int") == 0 || strcmp(ty, "int64") == 0 || strcmp(ty, "uint64") == 0 || strcmp(ty, "nat") == 0) {
        return fvm_val_int(fvm_val_to_i64(src));
    }
    if (strcmp(ty, "int32") == 0)  return fvm_val_int((int64_t)(int32_t)fvm_val_to_i64(src));
    if (strcmp(ty, "int16") == 0)  return fvm_val_int((int64_t)(int16_t)fvm_val_to_i64(src));
    if (strcmp(ty, "int8") == 0)   return fvm_val_int((int64_t)(int8_t)fvm_val_to_i64(src));
    if (strcmp(ty, "uint32") == 0) return fvm_val_int((int64_t)(uint32_t)fvm_val_to_i64(src));
    if (strcmp(ty, "uint16") == 0) return fvm_val_int((int64_t)(uint16_t)fvm_val_to_i64(src));
    if (strcmp(ty, "uint8") == 0 || strcmp(ty, "byte") == 0) return fvm_val_int((int64_t)(uint8_t)fvm_val_to_i64(src));
    if (strcmp(ty, "float") == 0 || strcmp(ty, "float64") == 0) {
        return fvm_val_float(fvm_val_to_f64(src));
    }
    if (strcmp(ty, "float32") == 0) {
        return fvm_val_float((double)(float)fvm_val_to_f64(src));
    }
    if (strcmp(ty, "float16") == 0) {
        return fvm_val_float(fvm_round_f16(fvm_val_to_f64(src)));
    }
    if (strcmp(ty, "fp8_e4m3") == 0) {
        return fvm_val_float(flux_cast_special_float(fvm_val_to_f64(src), 1));
    }
    if (strcmp(ty, "fp8_e5m2") == 0) {
        return fvm_val_float(flux_cast_special_float(fvm_val_to_f64(src), 2));
    }
    if (strcmp(ty, "bf16_e8m7") == 0) {
        return fvm_val_float(flux_cast_special_float(fvm_val_to_f64(src), 3));
    }
    if (strcmp(ty, "tf32_e8m10") == 0) {
        return fvm_val_float(flux_cast_special_float(fvm_val_to_f64(src), 4));
    }
    if (strcmp(ty, "bool") == 0) {
        return fvm_val_bool(fvm_val_to_bool(src));
    }
    if (strcmp(ty, "string") == 0 || strcmp(ty, "char") == 0) {
        return fvm_val_str_owned(fvm_val_format(src));
    }
    if (strcmp(ty, "set") == 0 || strncmp(ty, "set of", 6) == 0) {
        if (src.tag == FVM_VT_SET) return src;
        if (src.tag == FVM_VT_LIST && src.as.ptr) {
            FvmVal r; memset(&r, 0, sizeof(r));
            r.tag = FVM_VT_SET; r.as.ptr = flux_list_to_set(src.as.ptr);
            return r;
        }
        void *s = fvm_make_set();
        int64_t tag = 0; int64_t raw = fvm_val_to_rt_raw(src, &tag);
        flux_set_add_tagged(s, tag, raw);
        FvmVal r; memset(&r, 0, sizeof(r));
        r.tag = FVM_VT_SET; r.as.ptr = s;
        return r;
    }
    if (strcmp(ty, "list") == 0 || strncmp(ty, "list of", 7) == 0) {
        if (src.tag == FVM_VT_LIST) return src;
        if (src.tag == FVM_VT_SET && src.as.ptr) {
            FvmVal r; memset(&r, 0, sizeof(r));
            r.tag = FVM_VT_LIST; r.as.ptr = flux_set_to_list(src.as.ptr);
            return r;
        }
        void *l = flux_list_build(0, 0);
        int64_t tag = 0; int64_t raw = fvm_val_to_rt_raw(src, &tag);
        flux_list_push_tagged(l, tag, raw);
        FvmVal r; memset(&r, 0, sizeof(r));
        r.tag = FVM_VT_LIST; r.as.ptr = l;
        return r;
    }
    if (strcmp(ty, "map") == 0 || strncmp(ty, "map of", 6) == 0) {
        if (src.tag == FVM_VT_MAP || src.tag == FVM_VT_STRUCT) return src;
        if (src.tag == FVM_VT_LIST && src.as.ptr) {
            FvmVal r; memset(&r, 0, sizeof(r));
            r.tag = FVM_VT_MAP; r.as.ptr = flux_list_to_map(src.as.ptr);
            return r;
        }
        FvmVal r; memset(&r, 0, sizeof(r));
        r.tag = FVM_VT_MAP; r.as.ptr = flux_map_build(8);
        return r;
    }
    if (strcmp(ty, "complex32") == 0) {
        flux_complex_t *c = NULL;
        if (src.tag == FVM_VT_COMPLEX && src.as.ptr) {
            flux_complex_t *sc = (flux_complex_t *)src.as.ptr;
            c = flux_complex_create(fvm_round_f16(sc->re), fvm_round_f16(sc->im));
        } else if (src.tag == FVM_VT_STRING && src.as.ptr) {
            flux_complex_t *sc = flux_complex_from_str((const char *)src.as.ptr);
            c = sc ? flux_complex_create(fvm_round_f16(sc->re), fvm_round_f16(sc->im)) : flux_complex_create(0.0, 0.0);
        } else {
            c = flux_complex_create(fvm_round_f16(fvm_val_to_f64(src)), 0.0);
        }
        FvmVal r; memset(&r, 0, sizeof(r));
        r.tag = FVM_VT_COMPLEX; r.as.ptr = c;
        return r;
    }
    if (strcmp(ty, "complex") == 0 || strcmp(ty, "complex64") == 0 || strcmp(ty, "complex128") == 0) {
        if (src.tag == FVM_VT_COMPLEX) return src;
        flux_complex_t *c = NULL;
        if (src.tag == FVM_VT_STRING && src.as.ptr) {
            c = flux_complex_from_str((const char *)src.as.ptr);
        } else {
            c = flux_complex_create(fvm_val_to_f64(src), 0.0);
        }
        FvmVal r; memset(&r, 0, sizeof(r));
        r.tag = FVM_VT_COMPLEX; r.as.ptr = c;
        return r;
    }
    if (strcmp(ty, "datetime") == 0 || strcmp(ty, "DateTime") == 0) {
        if (src.tag == FVM_VT_STRING && src.as.ptr) {
            const char *s = (const char *)src.as.ptr;
            char *norm = flux_std_datetime_normalize(s);
            if (norm && norm != s) {
                return fvm_val_str_owned(norm);
            }
            return fvm_val_str_dup(s);
        }
        if (src.tag == FVM_VT_INT) {
            char *iso = flux_std_datetime_to_iso(src.as.i64);
            return fvm_val_str_owned(iso ? iso : strdup("1970-01-01T00:00:00.000000000Z"));
        }
        return fvm_val_str_owned(fvm_val_format(src));
    }
    return src;
}

/* ==============================================================================
 * Main Register VM Execution Engine (Direct Threaded Code)
 * ============================================================================== */

typedef struct {
    uint32_t func_id;
    uint32_t return_pc;
    uint32_t reg_base;
    uint16_t dst_reg;
    uint16_t num_regs;
} FvmFrame;

#define FVM_INIT_REG_STACK 65536u
#define FVM_MAX_FRAMES     4096u
#define FVM_MAX_ARGS       4096u

static bool ensure_reg_stack(FvmVal **stack, uint32_t *cap, uint32_t needed) {
    if (needed <= *cap) return true;
    uint32_t ncap = *cap;
    while (ncap < needed) {
        if (ncap > (1u << 24)) return false;
        ncap *= 2;
    }
    FvmVal *ns = (FvmVal *)realloc(*stack, (size_t)ncap * sizeof(FvmVal));
    if (!ns) return false;
    memset(ns + *cap, 0, (size_t)(ncap - *cap) * sizeof(FvmVal));
    *stack = ns;
    *cap = ncap;
    return true;
}

int fvm_v2_execute_module(
    FvmModuleV2 *mod,
    const char *stdin_text,
    int argc,
    char **argv,
    bool capture_io,
    FvmExecResult *out_res
) {
    if (out_res) memset(out_res, 0, sizeof(*out_res));
    if (!mod || mod->num_funcs == 0 || !mod->insns) {
        if (out_res) out_res->exit_code = 1;
        return 1;
    }

    uint64_t t_start = fvm_now_us();

    FvmExecCtx ctx;
    memset(&ctx, 0, sizeof(ctx));
    ctx.mod = mod;
    ctx.capture_io = capture_io;
    ctx.stdin_text = stdin_text;
    ctx.stdin_len = stdin_text ? strlen(stdin_text) : 0;
    ctx.argc = argc;
    ctx.argv = argv;

    uint32_t reg_cap = FVM_INIT_REG_STACK;
    uint32_t main_regs = mod->funcs[0].num_regs + 16;
    if (main_regs > reg_cap) reg_cap = main_regs * 2;
    FvmVal *reg_stack = (FvmVal *)calloc(reg_cap, sizeof(FvmVal));
    FvmFrame *frames = (FvmFrame *)malloc(FVM_MAX_FRAMES * sizeof(FvmFrame));
    FvmVal *arg_buf = (FvmVal *)malloc(FVM_MAX_ARGS * sizeof(FvmVal));
    FvmVal *globals = (mod->num_globals > 0) ? (FvmVal *)calloc(mod->num_globals, sizeof(FvmVal)) : NULL;

    if (!reg_stack || !frames || !arg_buf || (mod->num_globals > 0 && !globals)) {
        free(reg_stack); free(frames); free(arg_buf); free(globals);
        if (out_res) out_res->exit_code = 1;
        return 1;
    }

    const FvmVal   *consts  = mod->consts;
    const FvmFuncV2 *funcs  = mod->funcs;
    const FvmInsnV2 *all_code = mod->insns;
    char *const *strings    = mod->strings;

    uint32_t frame_top = 0;
    uint32_t cur_func  = 0;
    uint32_t reg_base  = 0;
    uint32_t cur_nregs = funcs[0].num_regs;
    FvmVal  *regs      = reg_stack;
    const FvmInsnV2 *code = all_code + funcs[0].code_offset;
    uint32_t code_len  = funcs[0].code_len;
    uint32_t pc        = 0;
    uint32_t arg_top   = 0;
    uint64_t insn_cnt  = 0;

    const FvmInsnV2 *ins;

#if defined(__GNUC__) || defined(__clang__)
    static const void *const dispatch[FVM_OP_COUNT] = {
        [FVM_OP_NOP]              = &&L_NOP,
        [FVM_OP_HALT]             = &&L_HALT,
        [FVM_OP_LOAD_CONST]       = &&L_LOAD_CONST,
        [FVM_OP_MOV]              = &&L_MOV,
        [FVM_OP_ALLOC]            = &&L_ALLOC,
        [FVM_OP_ADD]              = &&L_ADD,
        [FVM_OP_SUB]              = &&L_SUB,
        [FVM_OP_MUL]              = &&L_MUL,
        [FVM_OP_DIV_F]            = &&L_DIV_F,
        [FVM_OP_DIV_I]            = &&L_DIV_I,
        [FVM_OP_REM]              = &&L_REM,
        [FVM_OP_POW]              = &&L_POW,
        [FVM_OP_ROOT]             = &&L_ROOT,
        [FVM_OP_NEG]              = &&L_NEG,
        [FVM_OP_BAND]             = &&L_BAND,
        [FVM_OP_BOR]              = &&L_BOR,
        [FVM_OP_BXOR]             = &&L_BXOR,
        [FVM_OP_BSHL]             = &&L_BSHL,
        [FVM_OP_BSHR]             = &&L_BSHR,
        [FVM_OP_BSHRU]            = &&L_BSHRU,
        [FVM_OP_BNOT]             = &&L_BNOT,
        [FVM_OP_EQ]               = &&L_EQ,
        [FVM_OP_NE]               = &&L_NE,
        [FVM_OP_LT]               = &&L_LT,
        [FVM_OP_LE]               = &&L_LE,
        [FVM_OP_GT]               = &&L_GT,
        [FVM_OP_GE]               = &&L_GE,
        [FVM_OP_AND]              = &&L_AND,
        [FVM_OP_OR]               = &&L_OR,
        [FVM_OP_NOT]              = &&L_NOT,
        [FVM_OP_IN]               = &&L_IN,
        [FVM_OP_RANGE]            = &&L_RANGE,
        [FVM_OP_JMP]              = &&L_JMP,
        [FVM_OP_JIF]              = &&L_JIF,
        [FVM_OP_JIT]              = &&L_JIT,
        [FVM_OP_SHORT_CIRCUIT]    = &&L_SHORT_CIRCUIT,
        [FVM_OP_ARG1]             = &&L_ARG1,
        [FVM_OP_ARG2]             = &&L_ARG2,
        [FVM_OP_CALL_LOCAL]       = &&L_CALL_LOCAL,
        [FVM_OP_CALL_SYM]         = &&L_CALL_SYM,
        [FVM_OP_CALL_INTRINSIC]   = &&L_CALL_INTRINSIC,
        [FVM_OP_EMIT]             = &&L_EMIT,
        [FVM_OP_CONST_COMPLEX]    = &&L_CONST_COMPLEX,
        [FVM_OP_LIST_INIT]        = &&L_LIST_INIT,
        [FVM_OP_LIST_PUSH]        = &&L_LIST_PUSH,
        [FVM_OP_MAP_INIT]         = &&L_MAP_INIT,
        [FVM_OP_MAP_SET]          = &&L_MAP_SET,
        [FVM_OP_SET_INIT]         = &&L_SET_INIT,
        [FVM_OP_SET_ADD]          = &&L_SET_ADD,
        [FVM_OP_STRUCT_INIT]      = &&L_STRUCT_INIT,
        [FVM_OP_STRUCT_SET_FIELD] = &&L_STRUCT_SET_FIELD,
        [FVM_OP_GET_INDEX]        = &&L_GET_INDEX,
        [FVM_OP_SET_INDEX]        = &&L_SET_INDEX,
        [FVM_OP_GET_SLICE]        = &&L_GET_SLICE,
        [FVM_OP_GET_FIELD]        = &&L_GET_FIELD,
        [FVM_OP_SET_FIELD]        = &&L_SET_FIELD,
        [FVM_OP_COLL_LEN]         = &&L_COLL_LEN,
        [FVM_OP_COLL_GET]         = &&L_COLL_GET,
        [FVM_OP_IS_LIST]          = &&L_IS_LIST,
        [FVM_OP_DATAFLOW_JOIN]    = &&L_DATAFLOW_JOIN,
        [FVM_OP_CAST]             = &&L_CAST,
        [FVM_OP_PRINT]            = &&L_PRINT,
        [FVM_OP_LOAD_GLOBAL]      = &&L_LOAD_GLOBAL,
        [FVM_OP_STORE_GLOBAL]     = &&L_STORE_GLOBAL,
        [FVM_OP_ADD_I64]          = &&L_ADD_I64,
        [FVM_OP_SUB_I64]          = &&L_SUB_I64,
        [FVM_OP_MUL_I64]          = &&L_MUL_I64,
        [FVM_OP_INC_I64]          = &&L_INC_I64,
    };
    #define DISPATCH() do { \
        if (ctx.exited || pc >= code_len) goto L_HALT; \
        ins = &code[pc++]; \
        insn_cnt++; \
        goto *dispatch[ins->op]; \
    } while (0)
    #define CASE_OP(nm) L_##nm
    DISPATCH();
#else
    #define DISPATCH() continue
    #define CASE_OP(nm) case FVM_OP_##nm
    for (;;) {
        if (ctx.exited || pc >= code_len) break;
        ins = &code[pc++];
        insn_cnt++;
        switch (ins->op) {
#endif

    CASE_OP(NOP):
        DISPATCH();

    CASE_OP(LOAD_CONST):
        regs[ins->dst] = consts[ins->u.imm32];
        DISPATCH();

    CASE_OP(MOV):
        regs[ins->dst] = regs[ins->u.r.s1];
        DISPATCH();

    CASE_OP(ALLOC): {
        FvmVal init_v = fvm_val_nil();
        switch (ins->aux) {
            case 1: init_v = fvm_val_bool(false); break;
            case 2: init_v = fvm_val_int(0); break;
            case 3: init_v = fvm_val_float(0.0); break;
            case 4: init_v = fvm_val_str_dup(""); break;
            default: break;
        }
        regs[ins->dst] = init_v;
        DISPATCH();
    }

    CASE_OP(ADD): {
        FvmVal a = regs[ins->u.r.s1];
        FvmVal b = regs[ins->u.r.s2];
        if (a.tag == FVM_VT_INT && b.tag == FVM_VT_INT) {
            regs[ins->dst].tag = FVM_VT_INT;
            regs[ins->dst].as.i64 = a.as.i64 + b.as.i64;
        } else if (a.tag == FVM_VT_FLOAT && b.tag == FVM_VT_FLOAT) {
            regs[ins->dst].tag = FVM_VT_FLOAT;
            regs[ins->dst].as.f64 = a.as.f64 + b.as.f64;
        } else {
            regs[ins->dst] = fvm_add_slow(a, b);
        }
        DISPATCH();
    }

    CASE_OP(SUB): {
        FvmVal a = regs[ins->u.r.s1];
        FvmVal b = regs[ins->u.r.s2];
        if (a.tag == FVM_VT_INT && b.tag == FVM_VT_INT) {
            regs[ins->dst].tag = FVM_VT_INT;
            regs[ins->dst].as.i64 = a.as.i64 - b.as.i64;
        } else if (a.tag == FVM_VT_FLOAT && b.tag == FVM_VT_FLOAT) {
            regs[ins->dst].tag = FVM_VT_FLOAT;
            regs[ins->dst].as.f64 = a.as.f64 - b.as.f64;
        } else {
            regs[ins->dst] = fvm_sub_slow(a, b);
        }
        DISPATCH();
    }

    CASE_OP(MUL): {
        FvmVal a = regs[ins->u.r.s1];
        FvmVal b = regs[ins->u.r.s2];
        if (a.tag == FVM_VT_INT && b.tag == FVM_VT_INT) {
            regs[ins->dst].tag = FVM_VT_INT;
            regs[ins->dst].as.i64 = a.as.i64 * b.as.i64;
        } else if (a.tag == FVM_VT_FLOAT && b.tag == FVM_VT_FLOAT) {
            regs[ins->dst].tag = FVM_VT_FLOAT;
            regs[ins->dst].as.f64 = a.as.f64 * b.as.f64;
        } else {
            regs[ins->dst] = fvm_mul_slow(a, b);
        }
        DISPATCH();
    }

    CASE_OP(DIV_F): {
        double a = fvm_val_to_f64(regs[ins->u.r.s1]);
        double b = fvm_val_to_f64(regs[ins->u.r.s2]);
        regs[ins->dst] = fvm_val_float(b != 0.0 ? (a / b) : 0.0);
        DISPATCH();
    }

    CASE_OP(DIV_I): {
        int64_t a = fvm_val_to_i64(regs[ins->u.r.s1]);
        int64_t b = fvm_val_to_i64(regs[ins->u.r.s2]);
        if (b != 0) {
            int64_t qt;
            if (b == -1 && a == INT64_MIN) {
                qt = a;
            } else {
                int64_t r0 = a % b;
                if (r0 < 0) r0 += (b < 0 ? -b : b);
                qt = (a - r0) / b;
            }
            regs[ins->dst] = fvm_val_int(qt);
        } else {
            regs[ins->dst] = make_outcome(fvm_val_int(0), 1, "divisao por zero");
        }
        DISPATCH();
    }

    CASE_OP(REM): {
        FvmVal a = fvm_val_unwrap(regs[ins->u.r.s1]);
        FvmVal b = fvm_val_unwrap(regs[ins->u.r.s2]);
        if (a.tag == FVM_VT_FLOAT || b.tag == FVM_VT_FLOAT) {
            double da = fvm_val_to_f64(a), db = fvm_val_to_f64(b);
            regs[ins->dst] = fvm_val_float(db != 0.0 ? fmod(da, db) : 0.0);
        } else {
            int64_t ia = fvm_val_to_i64(a), ib = fvm_val_to_i64(b);
            if (ib == 0) {
                regs[ins->dst] = fvm_val_int(0);
            } else {
                int64_t r0 = ia % ib;
                if (r0 < 0) r0 += (ib < 0 ? -ib : ib);
                regs[ins->dst] = fvm_val_int(r0);
            }
        }
        DISPATCH();
    }

    CASE_OP(POW): {
        FvmVal a = fvm_val_unwrap(regs[ins->u.r.s1]);
        FvmVal b = fvm_val_unwrap(regs[ins->u.r.s2]);
        if (a.tag == FVM_VT_FLOAT || b.tag == FVM_VT_FLOAT) {
            regs[ins->dst] = fvm_val_float(pow(fvm_val_to_f64(a), fvm_val_to_f64(b)));
        } else {
            double r = pow((double)fvm_val_to_i64(a), (double)fvm_val_to_i64(b));
            regs[ins->dst] = fvm_val_int((int64_t)llround(r));
        }
        DISPATCH();
    }

    CASE_OP(ROOT): {
        double a = fvm_val_to_f64(regs[ins->u.r.s1]);
        double b = fvm_val_to_f64(regs[ins->u.r.s2]);
        regs[ins->dst] = fvm_val_float(b != 0.0 ? pow(a, 1.0 / b) : 0.0);
        DISPATCH();
    }

    CASE_OP(NEG): {
        FvmVal a = fvm_val_unwrap(regs[ins->u.r.s1]);
        if (a.tag == FVM_VT_INT) {
            regs[ins->dst] = fvm_val_int(-a.as.i64);
        } else if (a.tag == FVM_VT_FLOAT) {
            regs[ins->dst] = fvm_val_float(-a.as.f64);
        } else if (a.tag == FVM_VT_COMPLEX && a.as.ptr) {
            FvmVal v; memset(&v, 0, sizeof(v));
            v.tag = FVM_VT_COMPLEX;
            v.as.ptr = flux_complex_neg((flux_complex_t *)a.as.ptr);
            regs[ins->dst] = v;
        } else {
            regs[ins->dst] = fvm_val_int(-fvm_val_to_i64(a));
        }
        DISPATCH();
    }

    CASE_OP(BAND):
        regs[ins->dst] = fvm_val_int(fvm_val_to_i64(regs[ins->u.r.s1]) & fvm_val_to_i64(regs[ins->u.r.s2]));
        DISPATCH();
    CASE_OP(BOR):
        regs[ins->dst] = fvm_val_int(fvm_val_to_i64(regs[ins->u.r.s1]) | fvm_val_to_i64(regs[ins->u.r.s2]));
        DISPATCH();
    CASE_OP(BXOR):
        regs[ins->dst] = fvm_val_int(fvm_val_to_i64(regs[ins->u.r.s1]) ^ fvm_val_to_i64(regs[ins->u.r.s2]));
        DISPATCH();
    CASE_OP(BSHL):
        regs[ins->dst] = fvm_val_int(fvm_val_to_i64(regs[ins->u.r.s1]) << (fvm_val_to_i64(regs[ins->u.r.s2]) & 63));
        DISPATCH();
    CASE_OP(BSHR):
        regs[ins->dst] = fvm_val_int(fvm_val_to_i64(regs[ins->u.r.s1]) >> (fvm_val_to_i64(regs[ins->u.r.s2]) & 63));
        DISPATCH();
    CASE_OP(BSHRU):
        regs[ins->dst] = fvm_val_int((int64_t)((uint64_t)fvm_val_to_i64(regs[ins->u.r.s1]) >> (fvm_val_to_i64(regs[ins->u.r.s2]) & 63)));
        DISPATCH();
    CASE_OP(BNOT):
        regs[ins->dst] = fvm_val_int(~fvm_val_to_i64(regs[ins->u.r.s1]));
        DISPATCH();

    CASE_OP(EQ):
        regs[ins->dst] = fvm_val_bool(fvm_vals_equal(regs[ins->u.r.s1], regs[ins->u.r.s2]));
        DISPATCH();
    CASE_OP(NE):
        regs[ins->dst] = fvm_val_bool(!fvm_vals_equal(regs[ins->u.r.s1], regs[ins->u.r.s2]));
        DISPATCH();
    CASE_OP(LT): {
        FvmVal a = regs[ins->u.r.s1], b = regs[ins->u.r.s2];
        bool r = (a.tag == FVM_VT_INT && b.tag == FVM_VT_INT) ? (a.as.i64 < b.as.i64) : (fvm_vals_cmp(a, b) < 0);
        regs[ins->dst] = fvm_val_bool(r);
        DISPATCH();
    }
    CASE_OP(LE): {
        FvmVal a = regs[ins->u.r.s1], b = regs[ins->u.r.s2];
        bool r = (a.tag == FVM_VT_INT && b.tag == FVM_VT_INT) ? (a.as.i64 <= b.as.i64) : (fvm_vals_cmp(a, b) <= 0);
        regs[ins->dst] = fvm_val_bool(r);
        DISPATCH();
    }
    CASE_OP(GT): {
        FvmVal a = regs[ins->u.r.s1], b = regs[ins->u.r.s2];
        bool r = (a.tag == FVM_VT_INT && b.tag == FVM_VT_INT) ? (a.as.i64 > b.as.i64) : (fvm_vals_cmp(a, b) > 0);
        regs[ins->dst] = fvm_val_bool(r);
        DISPATCH();
    }
    CASE_OP(GE): {
        FvmVal a = regs[ins->u.r.s1], b = regs[ins->u.r.s2];
        bool r = (a.tag == FVM_VT_INT && b.tag == FVM_VT_INT) ? (a.as.i64 >= b.as.i64) : (fvm_vals_cmp(a, b) >= 0);
        regs[ins->dst] = fvm_val_bool(r);
        DISPATCH();
    }
    CASE_OP(AND):
        regs[ins->dst] = fvm_val_bool(fvm_val_to_bool(regs[ins->u.r.s1]) && fvm_val_to_bool(regs[ins->u.r.s2]));
        DISPATCH();
    CASE_OP(OR):
        regs[ins->dst] = fvm_val_bool(fvm_val_to_bool(regs[ins->u.r.s1]) || fvm_val_to_bool(regs[ins->u.r.s2]));
        DISPATCH();
    CASE_OP(NOT):
        regs[ins->dst] = fvm_val_bool(!fvm_val_to_bool(regs[ins->u.r.s1]));
        DISPATCH();
    CASE_OP(IN):
        regs[ins->dst] = fvm_do_in(regs[ins->u.r.s1], regs[ins->u.r.s2]);
        DISPATCH();
    CASE_OP(RANGE): {
        FvmVal r_a = fvm_val_unwrap(regs[ins->u.r.s1]);
        FvmVal r_b = fvm_val_unwrap(regs[ins->u.r.s2]);
        FvmRange *rg = (FvmRange *)malloc(sizeof(FvmRange));
        if (rg) {
            rg->has_start = (r_a.tag != FVM_VT_NIL) ? 1u : 0u;
            rg->has_end   = (r_b.tag != FVM_VT_NIL) ? 1u : 0u;
            rg->start = rg->has_start ? fvm_val_to_i64(r_a) : 1;
            rg->end   = rg->has_end   ? fvm_val_to_i64(r_b) : 0;
        }
        FvmVal v; memset(&v, 0, sizeof(v));
        v.tag = FVM_VT_RANGE; v.as.ptr = rg;
        regs[ins->dst] = v;
        DISPATCH();
    }

    CASE_OP(JMP):
        pc = ins->u.imm32;
        DISPATCH();
    CASE_OP(JIF):
        if (!fvm_val_to_bool(regs[ins->dst])) pc = ins->u.imm32;
        DISPATCH();
    CASE_OP(JIT):
        if (fvm_val_to_bool(regs[ins->dst])) pc = ins->u.imm32;
        DISPATCH();
    CASE_OP(SHORT_CIRCUIT): {
        FvmVal cv = regs[ins->dst];
        bool is_fail = false;
        if (cv.tag == FVM_VT_OUTCOME && cv.as.ptr) {
            is_fail = (((FvmOutcome *)cv.as.ptr)->is_fail != 0);
        } else if (cv.tag == FVM_VT_BOOL) {
            is_fail = (cv.as.i64 == 0);
        }
        if (is_fail) pc = ins->u.imm32;
        DISPATCH();
    }

    CASE_OP(ARG1):
        if (arg_top < FVM_MAX_ARGS) arg_buf[arg_top++] = regs[ins->u.r.s1];
        DISPATCH();
    CASE_OP(ARG2):
        if (arg_top + 1 < FVM_MAX_ARGS) {
            arg_buf[arg_top++] = regs[ins->u.r.s1];
            arg_buf[arg_top++] = regs[ins->u.r.s2];
        }
        DISPATCH();

    CASE_OP(CALL_LOCAL): {
        uint32_t fid = ins->u.imm32;
        uint8_t argc_call = ins->aux;
        uint32_t arg_start = (arg_top >= argc_call) ? (arg_top - argc_call) : 0;
        arg_top = arg_start;

        if (fid >= mod->num_funcs || frame_top >= FVM_MAX_FRAMES) {
            fvm_ctx_print_err(&ctx, "[FVM] Call stack overflow or invalid function id", 46, true);
            ctx.exit_code = 1;
            ctx.exited = true;
            goto L_HALT;
        }

        const FvmFuncV2 *callee = &funcs[fid];
        uint32_t new_base = reg_base + cur_nregs;
        uint32_t needed = new_base + callee->num_regs + 8;
        if (!ensure_reg_stack(&reg_stack, &reg_cap, needed)) {
            fvm_ctx_print_err(&ctx, "[FVM] Out of register stack memory", 34, true);
            ctx.exit_code = 1;
            ctx.exited = true;
            goto L_HALT;
        }

        frames[frame_top].func_id   = cur_func;
        frames[frame_top].return_pc = pc;
        frames[frame_top].reg_base  = reg_base;
        frames[frame_top].dst_reg   = ins->dst;
        frames[frame_top].num_regs  = (uint16_t)cur_nregs;
        frame_top++;

        reg_base = new_base;
        cur_func = fid;
        cur_nregs = callee->num_regs;
        regs = reg_stack + reg_base;
        /* Clear local register frame and bind arguments into 0..num_params-1 */
        if (cur_nregs > 0) {
            memset(regs, 0, (size_t)cur_nregs * sizeof(FvmVal));
        }
        uint32_t copy_n = argc_call < callee->num_params ? argc_call : callee->num_params;
        for (uint32_t k = 0; k < copy_n; k++) {
            regs[k] = fvm_val_unwrap(arg_buf[arg_start + k]);
        }
        code = all_code + callee->code_offset;
        code_len = callee->code_len;
        pc = 0;
        DISPATCH();
    }

    CASE_OP(CALL_INTRINSIC): {
        uint8_t argc_call = ins->aux;
        uint32_t arg_start = (arg_top >= argc_call) ? (arg_top - argc_call) : 0;
        arg_top = arg_start;
        FvmVal rv = fvm_intrinsic_call(&ctx, ins->u.imm32, arg_buf + arg_start, argc_call);
        if (ins->dst != FVM_REG_NONE) regs[ins->dst] = rv;
        DISPATCH();
    }

    CASE_OP(CALL_SYM): {
        uint8_t argc_call = ins->aux;
        uint32_t arg_start = (arg_top >= argc_call) ? (arg_top - argc_call) : 0;
        arg_top = arg_start;
        const char *sym = (ins->u.imm32 < mod->num_strings) ? strings[ins->u.imm32] : "";
        FvmVal rv = fvm_intrinsic_call_by_name(&ctx, sym, arg_buf + arg_start, argc_call);
        if (ins->dst != FVM_REG_NONE) regs[ins->dst] = rv;
        DISPATCH();
    }

    CASE_OP(EMIT): {
        FvmVal ev = (ins->dst != FVM_REG_NONE) ? regs[ins->dst] : fvm_val_nil();
        uint8_t is_fail = ins->aux;
        char *msg_s = NULL;
        bool need_wrap = (is_fail != 0);
        if (ins->u.r.s1 != FVM_REG_NONE) {
            msg_s = fvm_val_format(regs[ins->u.r.s1]);
            if (msg_s && strcmp(msg_s, "ok") != 0) need_wrap = true;
        }
        FvmVal ret_v = need_wrap ? make_outcome(ev, is_fail, msg_s ? msg_s : (is_fail ? "fail" : "ok"))
                                 : fvm_val_unwrap(ev);
        free(msg_s);

        if (frame_top == 0) {
            goto L_HALT;
        }
        frame_top--;
        FvmFrame fr = frames[frame_top];
        cur_func  = fr.func_id;
        reg_base  = fr.reg_base;
        cur_nregs = fr.num_regs;
        regs      = reg_stack + reg_base;
        code      = all_code + funcs[cur_func].code_offset;
        code_len  = funcs[cur_func].code_len;
        pc        = fr.return_pc;
        if (fr.dst_reg != FVM_REG_NONE) {
            regs[fr.dst_reg] = ret_v;
        }
        DISPATCH();
    }

    CASE_OP(CONST_COMPLEX): {
        const char *cs = (ins->u.imm32 < mod->num_strings) ? strings[ins->u.imm32] : "0i";
        flux_complex_t *c = flux_complex_from_str(cs);
        FvmVal v; memset(&v, 0, sizeof(v));
        v.tag = FVM_VT_COMPLEX; v.as.ptr = c;
        regs[ins->dst] = v;
        DISPATCH();
    }

    CASE_OP(LIST_INIT): {
        FvmVal v; memset(&v, 0, sizeof(v));
        v.tag = FVM_VT_LIST; v.as.ptr = flux_list_build(0, 0);
        regs[ins->dst] = v;
        DISPATCH();
    }

    CASE_OP(LIST_PUSH): {
        if (!regs[ins->dst].as.ptr) {
            regs[ins->dst].tag = FVM_VT_LIST;
            regs[ins->dst].as.ptr = flux_list_build(0, 0);
        }
        int64_t tag = 0;
        int64_t raw = fvm_val_to_rt_raw(regs[ins->u.r.s1], &tag);
        flux_list_push_tagged(regs[ins->dst].as.ptr, tag, raw);
        DISPATCH();
    }

    CASE_OP(MAP_INIT): {
        FvmVal v; memset(&v, 0, sizeof(v));
        v.tag = FVM_VT_MAP; v.as.ptr = flux_map_build(8);
        regs[ins->dst] = v;
        DISPATCH();
    }

    CASE_OP(MAP_SET): {
        if (!regs[ins->dst].as.ptr) {
            regs[ins->dst].tag = FVM_VT_MAP;
            regs[ins->dst].as.ptr = flux_map_build(8);
        }
        char *ks = fvm_val_format(regs[ins->u.r.s1]);
        int64_t tag = 0;
        int64_t raw = fvm_val_to_rt_raw(regs[ins->u.r.s2], &tag);
        flux_map_set(regs[ins->dst].as.ptr, ks, tag, raw);
        free(ks);
        DISPATCH();
    }

    CASE_OP(SET_INIT): {
        FvmVal v; memset(&v, 0, sizeof(v));
        v.tag = FVM_VT_SET; v.as.ptr = fvm_make_set();
        regs[ins->dst] = v;
        DISPATCH();
    }

    CASE_OP(SET_ADD): {
        if (!regs[ins->dst].as.ptr) {
            regs[ins->dst].tag = FVM_VT_SET;
            regs[ins->dst].as.ptr = fvm_make_set();
        }
        int64_t tag = 0;
        int64_t raw = fvm_val_to_rt_raw(regs[ins->u.r.s1], &tag);
        flux_set_add_tagged(regs[ins->dst].as.ptr, tag, raw);
        DISPATCH();
    }

    CASE_OP(STRUCT_INIT): {
        void *mp = flux_map_build(8);
        const char *sname = (ins->u.imm32 < mod->num_strings) ? strings[ins->u.imm32] : "";
        flux_map_set(mp, "_struct_name", 4, (int64_t)(uintptr_t)sname);
        FvmVal v; memset(&v, 0, sizeof(v));
        v.tag = FVM_VT_STRUCT; v.as.ptr = mp;
        regs[ins->dst] = v;
        DISPATCH();
    }

    CASE_OP(STRUCT_SET_FIELD): {
        void *mp = regs[ins->dst].as.ptr;
        if (mp && ins->u.r.s1 < mod->num_strings) {
            int64_t tag = 0;
            int64_t raw = fvm_val_to_rt_raw(regs[ins->u.r.s2], &tag);
            flux_map_set(mp, strings[ins->u.r.s1], tag, raw);
        }
        DISPATCH();
    }

    CASE_OP(GET_INDEX):
        regs[ins->dst] = fvm_do_get_index(regs[ins->u.r.s1], regs[ins->u.r.s2], false);
        DISPATCH();

    CASE_OP(SET_INDEX): {
        FvmVal obj = fvm_val_unwrap(regs[ins->dst]);
        FvmVal idx = regs[ins->u.r.s1];
        FvmVal val = regs[ins->u.r.s2];
        if (obj.tag == FVM_VT_LIST && obj.as.ptr) {
            int64_t i = fvm_val_to_i64(idx);
            int64_t tag = 0;
            int64_t raw = fvm_val_to_rt_raw(val, &tag);
            flux_list_set_tagged(obj.as.ptr, i, tag, raw);
        } else if ((obj.tag == FVM_VT_MAP || obj.tag == FVM_VT_STRUCT) && obj.as.ptr) {
            char *ks = fvm_val_format(idx);
            int64_t tag = 0;
            int64_t raw = fvm_val_to_rt_raw(val, &tag);
            flux_map_set(obj.as.ptr, ks, tag, raw);
            free(ks);
        }
        DISPATCH();
    }

    CASE_OP(GET_SLICE): {
        FvmVal s_v = fvm_val_nil(), e_v = fvm_val_nil();
        if (arg_top >= 2) {
            s_v = arg_buf[arg_top - 2];
            e_v = arg_buf[arg_top - 1];
            arg_top -= 2;
        }
        regs[ins->dst] = fvm_do_get_slice(regs[ins->u.r.s1], s_v, e_v);
        DISPATCH();
    }

    CASE_OP(GET_FIELD): {
        const char *fn = (ins->u.r.s2 < mod->num_strings) ? strings[ins->u.r.s2] : "";
        regs[ins->dst] = fvm_do_get_field(regs[ins->u.r.s1], fn);
        DISPATCH();
    }

    CASE_OP(SET_FIELD): {
        FvmVal obj = fvm_val_unwrap(regs[ins->dst]);
        if ((obj.tag == FVM_VT_STRUCT || obj.tag == FVM_VT_MAP) && obj.as.ptr && ins->u.r.s1 < mod->num_strings) {
            int64_t tag = 0;
            int64_t raw = fvm_val_to_rt_raw(regs[ins->u.r.s2], &tag);
            flux_map_set(obj.as.ptr, strings[ins->u.r.s1], tag, raw);
        }
        DISPATCH();
    }

    CASE_OP(COLL_LEN): {
        FvmVal a = fvm_val_unwrap(regs[ins->u.r.s1]);
        int64_t n = 0;
        if (a.tag == FVM_VT_STRING) n = a.as.ptr ? flux_str_utf8_len((const char *)a.as.ptr) : 0;
        else if (a.tag == FVM_VT_LIST || a.tag == FVM_VT_MAP || a.tag == FVM_VT_SET || a.tag == FVM_VT_STRUCT) {
            n = a.as.ptr ? flux_collection_len(a.as.ptr) : 0;
        } else if (a.tag == FVM_VT_RANGE && a.as.ptr) {
            FvmRange *rg = (FvmRange *)a.as.ptr;
            int64_t diff = rg->end - rg->start;
            n = (diff >= 0 ? diff : -diff) + 1;
        }
        regs[ins->dst] = fvm_val_int(n);
        DISPATCH();
    }

    CASE_OP(COLL_GET):
        regs[ins->dst] = fvm_do_get_index(regs[ins->u.r.s1], regs[ins->u.r.s2], true);
        DISPATCH();

    CASE_OP(IS_LIST): {
        FvmVal a = fvm_val_unwrap(regs[ins->u.r.s1]);
        regs[ins->dst] = fvm_val_bool(a.tag == FVM_VT_LIST);
        DISPATCH();
    }

    CASE_OP(DATAFLOW_JOIN): {
        FvmVal a = fvm_val_unwrap(regs[ins->u.r.s1]);
        FvmVal b = fvm_val_unwrap(regs[ins->u.r.s2]);
        void *lst = flux_list_build(0, 0);
        if (a.tag == FVM_VT_LIST && a.as.ptr) {
            flux_list_extend(lst, a.as.ptr);
        } else {
            int64_t t1 = 0; int64_t r1 = fvm_val_to_rt_raw(a, &t1);
            flux_list_push_tagged(lst, t1, r1);
        }
        if (b.tag == FVM_VT_LIST && b.as.ptr) {
            flux_list_extend(lst, b.as.ptr);
        } else {
            int64_t t2 = 0; int64_t r2 = fvm_val_to_rt_raw(b, &t2);
            flux_list_push_tagged(lst, t2, r2);
        }
        FvmVal v; memset(&v, 0, sizeof(v));
        v.tag = FVM_VT_LIST; v.as.ptr = lst;
        regs[ins->dst] = v;
        DISPATCH();
    }

    CASE_OP(CAST): {
        const char *ty = (ins->u.r.s2 < mod->num_strings) ? strings[ins->u.r.s2] : "";
        regs[ins->dst] = fvm_do_cast(regs[ins->u.r.s1], ty);
        DISPATCH();
    }

    CASE_OP(PRINT): {
        char *s = fvm_val_format(regs[ins->u.r.s1]);
        size_t slen = s ? strlen(s) : 0;
        if (s && slen >= 19) {
            char *norm = flux_std_datetime_normalize(s);
            if (norm && norm != s) {
                free(s);
                s = norm;
                slen = strlen(s);
            }
        }
        fvm_ctx_print(&ctx, s ? s : "", slen, ins->aux != 0);
        free(s);
        DISPATCH();
    }

    CASE_OP(LOAD_GLOBAL):
        if (ins->u.imm32 < mod->num_globals) {
            regs[ins->dst] = globals[ins->u.imm32];
        } else {
            regs[ins->dst] = fvm_val_nil();
        }
        DISPATCH();

    CASE_OP(STORE_GLOBAL):
        if (ins->u.imm32 < mod->num_globals) {
            globals[ins->u.imm32] = regs[ins->dst];
        }
        DISPATCH();

    CASE_OP(ADD_I64):
        regs[ins->dst].tag = FVM_VT_INT;
        regs[ins->dst].as.i64 = regs[ins->u.r.s1].as.i64 + regs[ins->u.r.s2].as.i64;
        DISPATCH();

    CASE_OP(SUB_I64):
        regs[ins->dst].tag = FVM_VT_INT;
        regs[ins->dst].as.i64 = regs[ins->u.r.s1].as.i64 - regs[ins->u.r.s2].as.i64;
        DISPATCH();

    CASE_OP(MUL_I64):
        regs[ins->dst].tag = FVM_VT_INT;
        regs[ins->dst].as.i64 = regs[ins->u.r.s1].as.i64 * regs[ins->u.r.s2].as.i64;
        DISPATCH();

    CASE_OP(INC_I64):
        regs[ins->dst].tag = FVM_VT_INT;
        regs[ins->dst].as.i64 += (int16_t)ins->u.r.s1;
        DISPATCH();

    CASE_OP(HALT):
#if !(defined(__GNUC__) || defined(__clang__))
        break;
        default: break;
        }
    }
#endif
    ;

    uint64_t t_end = fvm_now_us();

    free(reg_stack);
    free(frames);
    free(arg_buf);
    free(globals);

    if (out_res) {
        out_res->exit_code = ctx.exit_code;
        out_res->instructions = insn_cnt;
        out_res->elapsed_us = t_end - t_start;
        out_res->stdout_buf = ctx.out_buf.data;
        out_res->stdout_len = ctx.out_buf.len;
        out_res->stderr_buf = ctx.err_buf.data;
        out_res->stderr_len = ctx.err_buf.len;
    } else {
        fvm_sb_free(&ctx.out_buf);
        fvm_sb_free(&ctx.err_buf);
    }

    return ctx.exit_code;
}

void fvm_exec_result_free(FvmExecResult *res) {
    if (!res) return;
    free(res->stdout_buf);
    free(res->stderr_buf);
    res->stdout_buf = NULL;
    res->stderr_buf = NULL;
    res->stdout_len = 0;
    res->stderr_len = 0;
}
