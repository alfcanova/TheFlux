/* ==============================================================================
 * TheFlux Fast Virtual Machine v2 (FVM v2) — Binary Loader & Thread-Safe LRU Cache
 * Source: runtime/fvm/fvm_loader_v2.c
 * ============================================================================== */

#include "fvm_bytecode_v2.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <errno.h>

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <sys/stat.h>
#else
#include <pthread.h>
#include <sys/stat.h>
#include <unistd.h>
#endif

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
_Static_assert(sizeof(FvmInsnV2) == 8, "FvmInsnV2 must be exactly 8 bytes");
_Static_assert(sizeof(FvmVal) == 16, "FvmVal must be exactly 16 bytes");
#endif

/* ==============================================================================
 * Little-Endian Safe Binary Reader & FNV-1a 64-bit Hash
 * ============================================================================== */

static inline uint16_t rd_u16(const uint8_t *p) {
    return (uint16_t)p[0] | ((uint16_t)p[1] << 8);
}

static inline uint32_t rd_u32(const uint8_t *p) {
    return (uint32_t)p[0]
         | ((uint32_t)p[1] << 8)
         | ((uint32_t)p[2] << 16)
         | ((uint32_t)p[3] << 24);
}

static inline uint64_t rd_u64(const uint8_t *p) {
    return (uint64_t)rd_u32(p) | ((uint64_t)rd_u32(p + 4) << 32);
}

static uint64_t fnv1a_64(const uint8_t *data, size_t len) {
    uint64_t h = 14695981039346656037ULL;
    for (size_t i = 0; i < len; i++) {
        h ^= (uint64_t)data[i];
        h *= 1099511628211ULL;
    }
    return h;
}

static void set_err(char *buf, size_t sz, const char *msg) {
    if (buf && sz > 0) {
        snprintf(buf, sz, "%s", msg ? msg : "unknown error");
    }
}

/* ==============================================================================
 * Refcounting & Module Destruction
 * ============================================================================== */

void fvm_module_retain(FvmModuleV2 *mod) {
    if (!mod) return;
#ifdef _WIN32
    InterlockedIncrement((volatile LONG *)&mod->refcount);
#else
    __atomic_add_fetch(&mod->refcount, 1, __ATOMIC_RELAXED);
#endif
}

void fvm_module_release(FvmModuleV2 *mod) {
    if (!mod) return;
    int32_t rc;
#ifdef _WIN32
    rc = (int32_t)InterlockedDecrement((volatile LONG *)&mod->refcount);
#else
    rc = __atomic_sub_fetch(&mod->refcount, 1, __ATOMIC_ACQ_REL);
#endif
    if (rc > 0) return;

    free(mod->strings);
    free(mod->string_lens);
    free(mod->str_arena);
    free(mod->consts);
    free(mod->funcs);
    free(mod->param_tag_arena);
    free(mod->insns);
    free(mod);
}

/* ==============================================================================
 * Fast Symbol Table for Load-Time Function Resolution
 * ============================================================================== */

typedef struct {
    const char *name;
    uint32_t    hash;
    uint32_t    func_id;
} FnSymSlot;

static uint32_t fnv1a_32_str(const char *s) {
    uint32_t h = 2166136261u;
    while (*s) {
        h ^= (uint8_t)(*s++);
        h *= 16777619u;
    }
    return h;
}

static void fn_sym_insert(FnSymSlot *tab, uint32_t mask, const char *name, uint32_t fid) {
    if (!name || !*name) return;
    uint32_t h = fnv1a_32_str(name);
    uint32_t pos = h & mask;
    for (;;) {
        if (!tab[pos].name) {
            tab[pos].name = name;
            tab[pos].hash = h;
            tab[pos].func_id = fid;
            return;
        }
        if (tab[pos].hash == h && strcmp(tab[pos].name, name) == 0) {
            return; /* keep first registration */
        }
        pos = (pos + 1) & mask;
    }
}

static int32_t fn_sym_find(const FnSymSlot *tab, uint32_t mask, const char *name) {
    if (!name || !*name) return -1;
    uint32_t h = fnv1a_32_str(name);
    uint32_t pos = h & mask;
    for (;;) {
        if (!tab[pos].name) return -1;
        if (tab[pos].hash == h && strcmp(tab[pos].name, name) == 0) {
            return (int32_t)tab[pos].func_id;
        }
        pos = (pos + 1) & mask;
    }
}

static const char *strip_agent_prefix(const char *s) {
    if (!s) return s;
    const char *p = strstr(s, "::");
    if (p && p[2] != '\0') return p + 2;
    return s;
}

/* ==============================================================================
 * FLXB v2 Binary Deserializer
 * ============================================================================== */

FvmModuleV2 *fvm_module_load_bytes(const uint8_t *data, size_t len, char *err_buf, size_t err_sz) {
    if (!data || len < 40) {
        set_err(err_buf, err_sz, "Invalid FLXB v2 bytecode: file too small (< 40 bytes)");
        return NULL;
    }

    uint32_t magic = rd_u32(data);
    if (magic != FVM_FLXB_MAGIC_U32) {
        if (data[0] == '{' || data[0] == ' ' || data[0] == '\n' || data[0] == '\r') {
            set_err(err_buf, err_sz, "Legacy JSON .fvmbc detected; FVM v2 requires binary FLXB v2 (recompile with fluxc --target vm)");
        } else {
            set_err(err_buf, err_sz, "Invalid magic header: expected 'FLXB' v2 bytecode");
        }
        return NULL;
    }

    uint32_t version     = rd_u32(data + 4);
    uint32_t flags       = rd_u32(data + 8);
    uint32_t num_strings = rd_u32(data + 12);
    uint32_t num_consts  = rd_u32(data + 16);
    uint32_t num_funcs   = rd_u32(data + 20);
    uint32_t num_globals = rd_u32(data + 24);
    uint32_t total_insns = rd_u32(data + 28);
    uint64_t hdr_hash64  = rd_u64(data + 32);

    if (version != FVM_FLXB_VERSION) {
        char msg[128];
        snprintf(msg, sizeof(msg), "Unsupported FLXB bytecode version %u (expected %u)", version, FVM_FLXB_VERSION);
        set_err(err_buf, err_sz, msg);
        return NULL;
    }

    if (num_strings > 10000000u || num_consts > 10000000u ||
        num_funcs == 0 || num_funcs > 1000000u || total_insns > 100000000u) {
        set_err(err_buf, err_sz, "FLXB v2 header counts out of valid bounds");
        return NULL;
    }

    size_t pos = 40;

    /* Pass 1 over String Pool to compute total arena size */
    size_t str_start_pos = pos;
    size_t arena_bytes = 0;
    for (uint32_t i = 0; i < num_strings; i++) {
        if (pos + 4 > len) {
            set_err(err_buf, err_sz, "Truncated FLXB v2 string pool length");
            return NULL;
        }
        uint32_t slen = rd_u32(data + pos);
        pos += 4;
        if (slen > len - pos) {
            set_err(err_buf, err_sz, "Truncated FLXB v2 string data");
            return NULL;
        }
        arena_bytes += (size_t)slen + 1;
        pos += slen;
    }

    FvmModuleV2 *mod = (FvmModuleV2 *)calloc(1, sizeof(FvmModuleV2));
    if (!mod) {
        set_err(err_buf, err_sz, "Out of memory allocating FvmModuleV2");
        return NULL;
    }
    mod->refcount = 1;
    mod->version = version;
    mod->flags = flags;
    mod->content_hash64 = (hdr_hash64 != 0) ? hdr_hash64 : fnv1a_64(data, len);
    mod->num_strings = num_strings;
    mod->num_consts = num_consts;
    mod->num_funcs = num_funcs;
    mod->num_globals = num_globals;
    mod->total_insns = total_insns;

    /* Allocate & populate String Pool in one contiguous arena */
    if (num_strings > 0) {
        mod->strings = (char **)malloc((size_t)num_strings * sizeof(char *));
        mod->string_lens = (uint32_t *)malloc((size_t)num_strings * sizeof(uint32_t));
        mod->str_arena = (char *)malloc(arena_bytes > 0 ? arena_bytes : 1);
        if (!mod->strings || !mod->string_lens || !mod->str_arena) {
            set_err(err_buf, err_sz, "Out of memory allocating string pool");
            fvm_module_release(mod);
            return NULL;
        }
        size_t sp = str_start_pos;
        size_t aoff = 0;
        for (uint32_t i = 0; i < num_strings; i++) {
            uint32_t slen = rd_u32(data + sp);
            sp += 4;
            char *dst = mod->str_arena + aoff;
            if (slen > 0) memcpy(dst, data + sp, slen);
            dst[slen] = '\0';
            mod->strings[i] = dst;
            mod->string_lens[i] = slen;
            aoff += (size_t)slen + 1;
            sp += slen;
        }
    }

    /* Section 2: Constant Pool (12 bytes each) */
    if ((size_t)num_consts * 12u > len - pos) {
        set_err(err_buf, err_sz, "Truncated FLXB v2 constant pool");
        fvm_module_release(mod);
        return NULL;
    }
    if (num_consts > 0) {
        mod->consts = (FvmVal *)calloc(num_consts, sizeof(FvmVal));
        if (!mod->consts) {
            set_err(err_buf, err_sz, "Out of memory allocating constant pool");
            fvm_module_release(mod);
            return NULL;
        }
        for (uint32_t i = 0; i < num_consts; i++) {
            uint8_t kind = data[pos];
            uint64_t raw64 = rd_u64(data + pos + 4);
            pos += 12;

            FvmVal *cv = &mod->consts[i];
            switch (kind) {
                case FVM_CONST_NIL:
                    cv->tag = FVM_VT_NIL;
                    cv->as.i64 = 0;
                    break;
                case FVM_CONST_BOOL:
                    cv->tag = FVM_VT_BOOL;
                    cv->as.i64 = (raw64 != 0) ? 1 : 0;
                    break;
                case FVM_CONST_INT64:
                    cv->tag = FVM_VT_INT;
                    cv->as.i64 = (int64_t)raw64;
                    break;
                case FVM_CONST_FLOAT64: {
                    uint32_t sid = (uint32_t)raw64;
                    if (sid >= num_strings) {
                        set_err(err_buf, err_sz, "Invalid float constant string_id");
                        fvm_module_release(mod);
                        return NULL;
                    }
                    cv->tag = FVM_VT_FLOAT;
                    cv->as.f64 = strtod(mod->strings[sid], NULL);
                    break;
                }
                case FVM_CONST_STRING: {
                    uint32_t sid = (uint32_t)raw64;
                    if (sid >= num_strings) {
                        set_err(err_buf, err_sz, "Invalid string constant string_id");
                        fvm_module_release(mod);
                        return NULL;
                    }
                    cv->tag = FVM_VT_STRING;
                    cv->extra = mod->string_lens[sid];
                    cv->as.ptr = mod->strings[sid];
                    break;
                }
                default:
                    set_err(err_buf, err_sz, "Unknown constant kind in FLXB v2");
                    fvm_module_release(mod);
                    return NULL;
            }
        }
    }

    /* Section 3: Function Table */
    size_t fn_start_pos = pos;
    size_t total_param_tags = 0;
    for (uint32_t i = 0; i < num_funcs; i++) {
        if (pos + 24 > len) {
            set_err(err_buf, err_sz, "Truncated FLXB v2 function header");
            fvm_module_release(mod);
            return NULL;
        }
        uint16_t np = rd_u16(data + pos + 8);
        pos += 24;
        if (np > len - pos) {
            set_err(err_buf, err_sz, "Truncated FLXB v2 function param tags");
            fvm_module_release(mod);
            return NULL;
        }
        total_param_tags += np;
        pos += np;
    }

    mod->funcs = (FvmFuncV2 *)calloc(num_funcs, sizeof(FvmFuncV2));
    if (total_param_tags > 0) {
        mod->param_tag_arena = (uint8_t *)malloc(total_param_tags);
    }
    if (!mod->funcs || (total_param_tags > 0 && !mod->param_tag_arena)) {
        set_err(err_buf, err_sz, "Out of memory allocating function table");
        fvm_module_release(mod);
        return NULL;
    }

    size_t fp = fn_start_pos;
    size_t ptoff = 0;
    for (uint32_t i = 0; i < num_funcs; i++) {
        FvmFuncV2 *fn = &mod->funcs[i];
        fn->key_str_id  = rd_u32(data + fp);
        fn->name_str_id = rd_u32(data + fp + 4);
        fn->num_params  = rd_u16(data + fp + 8);
        fn->num_regs    = rd_u16(data + fp + 10);
        fn->code_offset = rd_u32(data + fp + 12);
        fn->code_len    = rd_u32(data + fp + 16);
        fn->ret_type_tag = data[fp + 20];
        fn->is_stdlib    = data[fp + 21];
        fp += 24;

        if (fn->key_str_id >= num_strings || fn->name_str_id >= num_strings) {
            set_err(err_buf, err_sz, "Invalid function name string_id");
            fvm_module_release(mod);
            return NULL;
        }
        if ((uint64_t)fn->code_offset + (uint64_t)fn->code_len > (uint64_t)total_insns) {
            set_err(err_buf, err_sz, "Function code range exceeds total_insns");
            fvm_module_release(mod);
            return NULL;
        }
        fn->key = mod->strings[fn->key_str_id];
        fn->name = mod->strings[fn->name_str_id];
        if (fn->num_params > 0) {
            fn->param_type_tags = mod->param_tag_arena + ptoff;
            memcpy(fn->param_type_tags, data + fp, fn->num_params);
            ptoff += fn->num_params;
            fp += fn->num_params;
        }
    }

    /* Section 4: Instruction Stream (8 bytes each) */
    if ((size_t)total_insns * 8u > len - pos) {
        set_err(err_buf, err_sz, "Truncated FLXB v2 instruction stream");
        fvm_module_release(mod);
        return NULL;
    }
    if (total_insns > 0) {
        mod->insns = (FvmInsnV2 *)malloc((size_t)total_insns * sizeof(FvmInsnV2));
        if (!mod->insns) {
            set_err(err_buf, err_sz, "Out of memory allocating instruction stream");
            fvm_module_release(mod);
            return NULL;
        }
        for (uint32_t i = 0; i < total_insns; i++) {
            mod->insns[i].op      = data[pos];
            mod->insns[i].aux     = data[pos + 1];
            mod->insns[i].dst     = rd_u16(data + pos + 2);
            mod->insns[i].u.imm32 = rd_u32(data + pos + 4);
            pos += 8;
        }
    }

    /* Load-time symbol resolution: CALL_SYM -> CALL_LOCAL or CALL_INTRINSIC */
    uint32_t hcap = 16;
    while (hcap < num_funcs * 4u) hcap <<= 1;
    FnSymSlot *ftab = (FnSymSlot *)calloc(hcap, sizeof(FnSymSlot));
    if (ftab) {
        uint32_t mask = hcap - 1;
        for (uint32_t i = 1; i < num_funcs; i++) {
            fn_sym_insert(ftab, mask, mod->funcs[i].key, i);
            fn_sym_insert(ftab, mask, mod->funcs[i].name, i);
            const char *bare = strip_agent_prefix(mod->funcs[i].key);
            if (bare != mod->funcs[i].key) {
                fn_sym_insert(ftab, mask, bare, i);
            }
        }
        for (uint32_t i = 0; i < total_insns; i++) {
            if (mod->insns[i].op == FVM_OP_CALL_SYM) {
                uint32_t sid = mod->insns[i].u.imm32;
                if (sid < num_strings) {
                    const char *sym = mod->strings[sid];
                    int32_t fid = fn_sym_find(ftab, mask, sym);
                    if (fid < 0) {
                        const char *bare = strip_agent_prefix(sym);
                        if (bare != sym) fid = fn_sym_find(ftab, mask, bare);
                    }
                    if (fid >= 0) {
                        mod->insns[i].op = FVM_OP_CALL_LOCAL;
                        mod->insns[i].u.imm32 = (uint32_t)fid;
                    } else {
                        int32_t iid = fvm_intrinsic_resolve(sym);
                        if (iid < 0) {
                            const char *bare = strip_agent_prefix(sym);
                            if (bare != sym) iid = fvm_intrinsic_resolve(bare);
                        }
                        if (iid >= 0) {
                            mod->insns[i].op = FVM_OP_CALL_INTRINSIC;
                            mod->insns[i].u.imm32 = (uint32_t)iid;
                        }
                    }
                }
            }
        }
        free(ftab);
    }

    return mod;
}

static uint8_t *read_entire_file(const char *path, size_t *out_len, char *err_buf, size_t err_sz) {
    FILE *f = fopen(path, "rb");
    if (!f) {
        char msg[320];
        snprintf(msg, sizeof(msg), "Cannot open bytecode file '%s': %s", path ? path : "(null)", strerror(errno));
        set_err(err_buf, err_sz, msg);
        return NULL;
    }
    if (fseek(f, 0, SEEK_END) != 0) {
        fclose(f);
        set_err(err_buf, err_sz, "Failed to seek bytecode file");
        return NULL;
    }
    long fsz = ftell(f);
    if (fsz < 0) {
        fclose(f);
        set_err(err_buf, err_sz, "Failed to get bytecode file size");
        return NULL;
    }
    rewind(f);
    uint8_t *buf = (uint8_t *)malloc((size_t)fsz + 1);
    if (!buf) {
        fclose(f);
        set_err(err_buf, err_sz, "Out of memory reading bytecode file");
        return NULL;
    }
    size_t got = (fsz > 0) ? fread(buf, 1, (size_t)fsz, f) : 0;
    fclose(f);
    buf[got] = 0;
    *out_len = got;
    return buf;
}

FvmModuleV2 *fvm_module_load_file(const char *path, char *err_buf, size_t err_sz) {
    size_t len = 0;
    uint8_t *buf = read_entire_file(path, &len, err_buf, err_sz);
    if (!buf) return NULL;
    FvmModuleV2 *mod = fvm_module_load_bytes(buf, len, err_buf, err_sz);
    free(buf);
    return mod;
}

/* ==============================================================================
 * Thread-Safe LRU Module Cache (Windows SRWLOCK / POSIX pthread_rwlock_t)
 * ============================================================================== */

typedef struct {
    char        *path;          /* NULL for buffer-only entries */
    int64_t      mtime_sec;
    uint64_t     file_size;
    uint64_t     content_hash64;
    uint64_t     last_tick;
    FvmModuleV2 *mod;
} FvmCacheEntry;

static FvmCacheEntry *g_cache = NULL;
static size_t         g_cache_cap = 0;
static size_t         g_cache_count = 0;
static uint64_t       g_cache_tick = 1;
static uint64_t       g_cache_hits = 0;
static uint64_t       g_cache_misses = 0;
static bool           g_cache_inited = false;

#ifdef _WIN32
static SRWLOCK g_cache_lock = SRWLOCK_INIT;
#define CACHE_RLOCK()   AcquireSRWLockShared(&g_cache_lock)
#define CACHE_RUNLOCK() ReleaseSRWLockShared(&g_cache_lock)
#define CACHE_WLOCK()   AcquireSRWLockExclusive(&g_cache_lock)
#define CACHE_WUNLOCK() ReleaseSRWLockExclusive(&g_cache_lock)
#else
static pthread_rwlock_t g_cache_lock = PTHREAD_RWLOCK_INITIALIZER;
#define CACHE_RLOCK()   pthread_rwlock_rdlock(&g_cache_lock)
#define CACHE_RUNLOCK() pthread_rwlock_unlock(&g_cache_lock)
#define CACHE_WLOCK()   pthread_rwlock_wrlock(&g_cache_lock)
#define CACHE_WUNLOCK() pthread_rwlock_unlock(&g_cache_lock)
#endif

void fvm_cache_init(size_t max_entries) {
    CACHE_WLOCK();
    if (!g_cache_inited) {
        g_cache_cap = (max_entries > 0) ? max_entries : 64;
        g_cache = (FvmCacheEntry *)calloc(g_cache_cap, sizeof(FvmCacheEntry));
        g_cache_count = 0;
        g_cache_tick = 1;
        g_cache_hits = 0;
        g_cache_misses = 0;
        g_cache_inited = (g_cache != NULL);
    }
    CACHE_WUNLOCK();
}

void fvm_cache_clear(void) {
    CACHE_WLOCK();
    if (g_cache) {
        for (size_t i = 0; i < g_cache_count; i++) {
            free(g_cache[i].path);
            fvm_module_release(g_cache[i].mod);
        }
        memset(g_cache, 0, g_cache_cap * sizeof(FvmCacheEntry));
        g_cache_count = 0;
    }
    CACHE_WUNLOCK();
}

void fvm_cache_shutdown(void) {
    CACHE_WLOCK();
    if (g_cache) {
        for (size_t i = 0; i < g_cache_count; i++) {
            free(g_cache[i].path);
            fvm_module_release(g_cache[i].mod);
        }
        free(g_cache);
        g_cache = NULL;
        g_cache_count = 0;
        g_cache_cap = 0;
        g_cache_inited = false;
    }
    CACHE_WUNLOCK();
}

void fvm_cache_stats(uint64_t *out_hits, uint64_t *out_misses, size_t *out_entries) {
    CACHE_RLOCK();
    if (out_hits)    *out_hits = g_cache_hits;
    if (out_misses)  *out_misses = g_cache_misses;
    if (out_entries) *out_entries = g_cache_count;
    CACHE_RUNLOCK();
}

static bool get_file_stat(const char *path, int64_t *out_mtime, uint64_t *out_size) {
#ifdef _WIN32
    struct _stat64 st;
    if (_stat64(path, &st) != 0) return false;
    *out_mtime = (int64_t)st.st_mtime;
    *out_size = (uint64_t)st.st_size;
    return true;
#else
    struct stat st;
    if (stat(path, &st) != 0) return false;
    *out_mtime = (int64_t)st.st_mtime;
    *out_size = (uint64_t)st.st_size;
    return true;
#endif
}

static void cache_insert_locked(const char *path, int64_t mtime, uint64_t fsize, uint64_t hash64, FvmModuleV2 *mod) {
    if (!g_cache || g_cache_cap == 0) return;

    /* Update existing matching entry if present */
    for (size_t i = 0; i < g_cache_count; i++) {
        bool same_path = (path && g_cache[i].path && strcmp(g_cache[i].path, path) == 0);
        bool same_buf = (!path && !g_cache[i].path && g_cache[i].content_hash64 == hash64 && g_cache[i].file_size == fsize);
        if (same_path || same_buf) {
            fvm_module_release(g_cache[i].mod);
            fvm_module_retain(mod);
            g_cache[i].mtime_sec = mtime;
            g_cache[i].file_size = fsize;
            g_cache[i].content_hash64 = hash64;
            g_cache[i].last_tick = ++g_cache_tick;
            g_cache[i].mod = mod;
            return;
        }
    }

    size_t slot = 0;
    if (g_cache_count < g_cache_cap) {
        slot = g_cache_count++;
    } else {
        /* Evict LRU entry */
        uint64_t min_tick = g_cache[0].last_tick;
        slot = 0;
        for (size_t i = 1; i < g_cache_count; i++) {
            if (g_cache[i].last_tick < min_tick) {
                min_tick = g_cache[i].last_tick;
                slot = i;
            }
        }
        free(g_cache[slot].path);
        fvm_module_release(g_cache[slot].mod);
    }

    g_cache[slot].path = path ? strdup(path) : NULL;
    g_cache[slot].mtime_sec = mtime;
    g_cache[slot].file_size = fsize;
    g_cache[slot].content_hash64 = hash64;
    g_cache[slot].last_tick = ++g_cache_tick;
    fvm_module_retain(mod);
    g_cache[slot].mod = mod;
}

FvmModuleV2 *fvm_cache_get_or_load_file(const char *path, bool *out_hit, char *err_buf, size_t err_sz) {
    if (out_hit) *out_hit = false;
    if (!path) {
        set_err(err_buf, err_sz, "Null path");
        return NULL;
    }
    if (!g_cache_inited) fvm_cache_init(64);

    int64_t mtime = 0;
    uint64_t fsize = 0;
    if (!get_file_stat(path, &mtime, &fsize)) {
        char msg[320];
        snprintf(msg, sizeof(msg), "Bytecode file not found: %s", path);
        set_err(err_buf, err_sz, msg);
        return NULL;
    }

    CACHE_WLOCK();
    for (size_t i = 0; i < g_cache_count; i++) {
        if (g_cache[i].path && strcmp(g_cache[i].path, path) == 0 &&
            g_cache[i].mtime_sec == mtime && g_cache[i].file_size == fsize) {
            g_cache[i].last_tick = ++g_cache_tick;
            g_cache_hits++;
            FvmModuleV2 *mod = g_cache[i].mod;
            fvm_module_retain(mod);
            CACHE_WUNLOCK();
            if (out_hit) *out_hit = true;
            return mod;
        }
    }
    g_cache_misses++;
    CACHE_WUNLOCK();

    size_t len = 0;
    uint8_t *buf = read_entire_file(path, &len, err_buf, err_sz);
    if (!buf) return NULL;
    uint64_t h64 = fnv1a_64(buf, len);
    FvmModuleV2 *mod = fvm_module_load_bytes(buf, len, err_buf, err_sz);
    free(buf);
    if (!mod) return NULL;

    CACHE_WLOCK();
    cache_insert_locked(path, mtime, (uint64_t)len, h64, mod);
    CACHE_WUNLOCK();
    return mod;
}

FvmModuleV2 *fvm_cache_get_or_load_bytes(const uint8_t *data, size_t len, bool *out_hit, char *err_buf, size_t err_sz) {
    if (out_hit) *out_hit = false;
    if (!data || len == 0) {
        set_err(err_buf, err_sz, "Empty bytecode buffer");
        return NULL;
    }
    if (!g_cache_inited) fvm_cache_init(64);

    uint64_t h64 = fnv1a_64(data, len);

    CACHE_WLOCK();
    for (size_t i = 0; i < g_cache_count; i++) {
        if (g_cache[i].content_hash64 == h64 && g_cache[i].file_size == (uint64_t)len) {
            g_cache[i].last_tick = ++g_cache_tick;
            g_cache_hits++;
            FvmModuleV2 *mod = g_cache[i].mod;
            fvm_module_retain(mod);
            CACHE_WUNLOCK();
            if (out_hit) *out_hit = true;
            return mod;
        }
    }
    g_cache_misses++;
    CACHE_WUNLOCK();

    FvmModuleV2 *mod = fvm_module_load_bytes(data, len, err_buf, err_sz);
    if (!mod) return NULL;

    CACHE_WLOCK();
    cache_insert_locked(NULL, 0, (uint64_t)len, h64, mod);
    CACHE_WUNLOCK();
    return mod;
}
