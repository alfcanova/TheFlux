/* ==============================================================================
 * TheFlux Fast Virtual Machine v2 (FVM v2) — Binary Bytecode Format (FLXB)
 * Header: runtime/fvm/fvm_bytecode_v2.h
 * ============================================================================== */

#ifndef FVM_BYTECODE_V2_H
#define FVM_BYTECODE_V2_H

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

#define FVM_FLXB_MAGIC_0 'F'
#define FVM_FLXB_MAGIC_1 'L'
#define FVM_FLXB_MAGIC_2 'X'
#define FVM_FLXB_MAGIC_3 'B'
#define FVM_FLXB_MAGIC_U32 0x42584C46u /* 'FLXB' little-endian */
#define FVM_FLXB_VERSION   2u
#define FVM_REG_NONE       0xFFFFu

/* Constant pool entry kinds */
typedef enum {
    FVM_CONST_NIL     = 0,
    FVM_CONST_BOOL    = 1,
    FVM_CONST_INT64   = 2,
    FVM_CONST_FLOAT64 = 3, /* raw64 holds string_id of float literal; parsed to double at load */
    FVM_CONST_STRING  = 4  /* raw64 holds string_id */
} FvmConstKind;

/* Register-based ISA opcodes (fixed 8-byte instruction) */
typedef enum {
    FVM_OP_NOP = 0,
    FVM_OP_HALT = 1,
    FVM_OP_LOAD_CONST = 2,       /* dst = consts[imm32] */
    FVM_OP_MOV = 3,              /* dst = regs[s1] */
    FVM_OP_ALLOC = 4,            /* regs[dst] = nil (or typed default in aux) */

    /* Arithmetic */
    FVM_OP_ADD = 5,              /* dst = regs[s1] + regs[s2] */
    FVM_OP_SUB = 6,              /* dst = regs[s1] - regs[s2] */
    FVM_OP_MUL = 7,              /* dst = regs[s1] * regs[s2] */
    FVM_OP_DIV_F = 8,            /* dst = regs[s1] /f regs[s2] */
    FVM_OP_DIV_I = 9,            /* dst = regs[s1] /i regs[s2] */
    FVM_OP_REM = 10,             /* dst = regs[s1] /r regs[s2] */
    FVM_OP_POW = 11,             /* dst = regs[s1] ^e regs[s2] */
    FVM_OP_ROOT = 12,            /* dst = regs[s1] ^r regs[s2] */
    FVM_OP_NEG = 13,             /* dst = -regs[s1] */

    /* Bitwise */
    FVM_OP_BAND = 14,
    FVM_OP_BOR = 15,
    FVM_OP_BXOR = 16,
    FVM_OP_BSHL = 17,
    FVM_OP_BSHR = 18,
    FVM_OP_BSHRU = 19,
    FVM_OP_BNOT = 20,

    /* Comparisons & Logic */
    FVM_OP_EQ = 21,
    FVM_OP_NE = 22,
    FVM_OP_LT = 23,
    FVM_OP_LE = 24,
    FVM_OP_GT = 25,
    FVM_OP_GE = 26,
    FVM_OP_AND = 27,
    FVM_OP_OR = 28,
    FVM_OP_NOT = 29,
    FVM_OP_IN = 30,
    FVM_OP_RANGE = 31,

    /* Control Flow */
    FVM_OP_JMP = 32,             /* pc = code_base + imm32 */
    FVM_OP_JIF = 33,             /* if (!truthy(regs[dst])) pc = code_base + imm32 */
    FVM_OP_JIT = 34,             /* if (truthy(regs[dst]))  pc = code_base + imm32 */
    FVM_OP_SHORT_CIRCUIT = 35,   /* if (is_fail_or_false_bool(regs[dst])) pc = code_base + imm32 */

    /* Calls & Return */
    FVM_OP_ARG1 = 36,            /* push_arg(regs[s1]) */
    FVM_OP_ARG2 = 37,            /* push_arg(regs[s1]); push_arg(regs[s2]) */
    FVM_OP_CALL_LOCAL = 38,      /* dst = call funcs[imm32](argc=aux) */
    FVM_OP_CALL_SYM = 39,        /* load-time resolved -> CALL_INTRINSIC or CALL_LOCAL */
    FVM_OP_CALL_INTRINSIC = 40,  /* dst = g_intrinsics[imm32](vm, args, aux) */
    FVM_OP_EMIT = 41,            /* aux: 0=nice, 1=fail; dst=val_reg, s1=msg_reg (or FVM_REG_NONE) */

    /* Complex & Collections & Structs */
    FVM_OP_CONST_COMPLEX = 42,   /* dst = complex_from_str(strings[imm32]) */
    FVM_OP_LIST_INIT = 43,       /* dst = new list */
    FVM_OP_LIST_PUSH = 44,       /* push regs[s1] into list regs[dst] */
    FVM_OP_MAP_INIT = 45,        /* dst = new map */
    FVM_OP_MAP_SET = 46,         /* map regs[dst][regs[s1]] = regs[s2] */
    FVM_OP_SET_INIT = 47,        /* dst = new set */
    FVM_OP_SET_ADD = 48,         /* set regs[dst].add(regs[s1]) */
    FVM_OP_STRUCT_INIT = 49,     /* dst = new struct(name = strings[imm32]) */
    FVM_OP_STRUCT_SET_FIELD = 50,/* struct regs[dst].field(strings[s1]) = regs[s2] */
    FVM_OP_GET_INDEX = 51,       /* dst = regs[s1][regs[s2]] */
    FVM_OP_SET_INDEX = 52,       /* regs[dst][regs[s1]] = regs[s2] */
    FVM_OP_GET_SLICE = 53,       /* dst = slice(regs[s1], arg0, arg1) */
    FVM_OP_GET_FIELD = 54,       /* dst = regs[s1].field(strings[s2]) */
    FVM_OP_SET_FIELD = 55,       /* regs[dst].field(strings[s1]) = regs[s2] */
    FVM_OP_COLL_LEN = 56,        /* dst = len(regs[s1]) */
    FVM_OP_COLL_GET = 57,        /* dst = coll_get(regs[s1], regs[s2]) */
    FVM_OP_IS_LIST = 58,         /* dst = is_list(regs[s1]) */
    FVM_OP_DATAFLOW_JOIN = 59,   /* dst = join(regs[s1], regs[s2]) */
    FVM_OP_CAST = 60,            /* dst = cast(regs[s1], type=strings[s2]) */
    FVM_OP_PRINT = 61,           /* print regs[s1] (aux: 1=println, 0=print) */
    FVM_OP_LOAD_GLOBAL = 62,     /* dst = globals[imm32] */
    FVM_OP_STORE_GLOBAL = 63,    /* globals[imm32] = regs[dst] */

    /* Superinstructions (peephole fused) */
    FVM_OP_ADD_I64 = 64,         /* fast int64 add */
    FVM_OP_SUB_I64 = 65,         /* fast int64 sub */
    FVM_OP_MUL_I64 = 66,         /* fast int64 mul */
    FVM_OP_INC_I64 = 67,         /* regs[dst].i64 += (int16_t)s1 */

    FVM_OP_COUNT = 68
} FvmOpV2;

/* Fixed 8-byte instruction */
typedef struct {
    uint8_t  op;
    uint8_t  aux;
    uint16_t dst;
    union {
        struct {
            uint16_t s1;
            uint16_t s2;
        } r;
        uint32_t imm32;
    } u;
} FvmInsnV2;

/* Tagged runtime value (16 bytes, directly compatible with libfluxrt pointers) */
typedef enum {
    FVM_VT_NIL     = 0,
    FVM_VT_BOOL    = 1,
    FVM_VT_INT     = 2,
    FVM_VT_FLOAT   = 3,
    FVM_VT_STRING  = 4,
    FVM_VT_LIST    = 5,
    FVM_VT_MAP     = 6,
    FVM_VT_SET     = 7,
    FVM_VT_STRUCT  = 8,
    FVM_VT_COMPLEX = 9,
    FVM_VT_OUTCOME = 10,
    FVM_VT_RANGE   = 11
} FvmValTag;

typedef struct FvmVal {
    uint8_t  tag;
    uint8_t  flags;
    uint16_t aux;
    uint32_t extra;
    union {
        int64_t  i64;
        double   f64;
        void    *ptr;
    } as;
} FvmVal;

typedef struct {
    uint32_t key_str_id;
    uint32_t name_str_id;
    const char *key;
    const char *name;
    uint16_t num_params;
    uint16_t num_regs;
    uint32_t code_offset;
    uint32_t code_len;
    uint8_t  ret_type_tag;
    uint8_t  is_stdlib;
    uint8_t *param_type_tags;
} FvmFuncV2;

typedef struct FvmModuleV2 {
    uint32_t    version;
    uint32_t    flags;
    uint64_t    content_hash64;
    uint32_t    num_strings;
    char      **strings;
    uint32_t   *string_lens;
    uint32_t    num_consts;
    FvmVal     *consts;
    uint32_t    num_funcs;
    FvmFuncV2  *funcs;
    uint32_t    total_insns;
    FvmInsnV2  *insns;
    uint32_t    num_globals;
    char       *str_arena;
    uint8_t    *param_tag_arena;
    /* Refcount for shared LRU module cache across worker threads */
    volatile int32_t refcount;
} FvmModuleV2;

/* Loader API */
FvmModuleV2 *fvm_module_load_bytes(const uint8_t *data, size_t len, char *err_buf, size_t err_sz);
FvmModuleV2 *fvm_module_load_file(const char *path, char *err_buf, size_t err_sz);
void fvm_module_retain(FvmModuleV2 *mod);
void fvm_module_release(FvmModuleV2 *mod);

/* Thread-safe LRU Module Cache API */
void fvm_cache_init(size_t max_entries);
void fvm_cache_shutdown(void);
void fvm_cache_clear(void);
FvmModuleV2 *fvm_cache_get_or_load_file(const char *path, bool *out_hit, char *err_buf, size_t err_sz);
FvmModuleV2 *fvm_cache_get_or_load_bytes(const uint8_t *data, size_t len, bool *out_hit, char *err_buf, size_t err_sz);
void fvm_cache_stats(uint64_t *out_hits, uint64_t *out_misses, size_t *out_entries);

/* Execution Engine API */
typedef struct FvmExecResult {
    int32_t  exit_code;
    uint64_t instructions;
    uint64_t elapsed_us;
    char    *stdout_buf;
    size_t   stdout_len;
    char    *stderr_buf;
    size_t   stderr_len;
} FvmExecResult;

int fvm_v2_execute_module(
    FvmModuleV2 *mod,
    const char *stdin_text,
    int argc,
    char **argv,
    bool capture_io,
    FvmExecResult *out_res
);
void fvm_exec_result_free(FvmExecResult *res);

/* Intrinsic Resolution API */
int32_t fvm_intrinsic_resolve(const char *name);

#ifdef __cplusplus
}
#endif

#endif /* FVM_BYTECODE_V2_H */
