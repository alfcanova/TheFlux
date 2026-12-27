/* ==============================================================================
 * TheFlux Native Runtime: Value Boxing & Coercion
 * Source: runtime/src/core/value.c
 * ============================================================================== */

#include "flux/types.h"
#include "flux/collections.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

extern bool flux_is_cstr_ptr(const void *p);
extern int64_t flux_get_last_tag(int64_t val);
extern char *flux_val_to_str(int64_t val);

FluxValue flux_val_int(int64_t val) {
    FluxValue v;
    v.tag = FLUX_TYPE_INT64;
    v.as.ival = val;
    return v;
}

FluxValue flux_val_float(double val) {
    FluxValue v;
    v.tag = FLUX_TYPE_FLOAT64;
    v.as.fval = val;
    return v;
}

FluxValue flux_val_bool(bool val) {
    FluxValue v;
    v.tag = FLUX_TYPE_BOOL;
    v.as.bval = val;
    return v;
}

FluxValue flux_val_string(char *val) {
    FluxValue v;
    v.tag = FLUX_TYPE_STRING;
    v.as.sval = val;
    return v;
}

FluxValue flux_val_nil(void) {
    FluxValue v;
    v.tag = FLUX_TYPE_NIL;
    v.as.pval = NULL;
    return v;
}

static const char *flux_spy_row_elem_type(const flux_simd_row_t *row) {
    if (!row) return "data";
    int64_t tag = row->tag;
    int64_t val = row->val;
    if (tag == 2) return "int64";
    if (tag == 3) return "float64";
    if (tag == 4) return "string";
    if (tag == 1) return "bool";
    if (tag == 10 || tag == 8) return "complex";
    if (tag == 6) return "map";
    if (tag == 7) return "set";
    if (tag == 5) return "list";
    const void *vp = (const void *)(uintptr_t)val;
    if (flux_is_collection_ptr(vp, 0)) return "list";
    if (flux_is_collection_ptr(vp, 1)) return "set";
    if (flux_is_collection_ptr(vp, 2)) return "map";
    if (flux_is_cstr_ptr(vp)) return "string";
    int64_t lt = flux_get_last_tag(val);
    if (lt == 3) return "float64";
    if (lt == 1 && (val == 0 || val == 1)) return "bool";
    return "int64";
}

void flux_spy_emit_rt(int64_t val_bits, int64_t val_kind, const char *origin_s, int64_t liveness_deg, int64_t flags) {
    const char *orig = (origin_s && flux_is_readable_ptr(origin_s, 1) && origin_s[0] != '\0') ? origin_s : "AST_EXPR";
    printf("[SPY TELEMETRY - Origem: %s]\n", orig);

    int64_t eff_kind = val_kind;
    const void *vp = (const void *)(uintptr_t)val_bits;
    if (eff_kind == 0) {
        int64_t lt = flux_get_last_tag(val_bits);
        if (val_bits == 0 && lt == 0) {
            eff_kind = 0;
        } else if (lt == 1 && (val_bits == 0 || val_bits == 1)) {
            eff_kind = 7;
        } else if (lt == 3) {
            eff_kind = 2;
        } else if (flux_is_collection_ptr(vp, -1)) {
            const flux_simd_list_t *cl = (const flux_simd_list_t *)vp;
            eff_kind = (cl->kind == 2) ? 5 : 4;
        } else if (flux_is_cstr_ptr(vp)) {
            eff_kind = 3;
        } else {
            eff_kind = 1;
        }
    }

    char *alloc_str = NULL;
    if (eff_kind == 4) {
        int64_t d1 = 0;
        int64_t rk = 1;
        char shp[96];
        const char *elem_t = "data";
        const flux_simd_list_t *l1 = flux_is_collection_ptr(vp, -1) ? (const flux_simd_list_t *)vp : NULL;
        if (l1) {
            d1 = l1->len;
        }
        snprintf(shp, sizeof(shp), "%lld", (long long)d1);
        if (l1 && d1 > 0) {
            const flux_simd_row_t *rows1 = (const flux_simd_row_t *)(uintptr_t)l1->data_ptr;
            if (rows1 && flux_is_readable_ptr(rows1, sizeof(flux_simd_row_t))) {
                const void *v1 = (const void *)(uintptr_t)rows1[0].val;
                if (flux_is_collection_ptr(v1, 0)) {
                    rk = 2;
                    const flux_simd_list_t *l2 = (const flux_simd_list_t *)v1;
                    int64_t d2 = l2->len;
                    snprintf(shp, sizeof(shp), "%lld,%lld", (long long)d1, (long long)d2);
                    if (d2 > 0) {
                        const flux_simd_row_t *rows2 = (const flux_simd_row_t *)(uintptr_t)l2->data_ptr;
                        if (rows2 && flux_is_readable_ptr(rows2, sizeof(flux_simd_row_t))) {
                            const void *v2 = (const void *)(uintptr_t)rows2[0].val;
                            if (flux_is_collection_ptr(v2, 0)) {
                                rk = 3;
                                const flux_simd_list_t *l3 = (const flux_simd_list_t *)v2;
                                int64_t d3 = l3->len;
                                snprintf(shp, sizeof(shp), "%lld,%lld,%lld", (long long)d1, (long long)d2, (long long)d3);
                                if (d3 > 0) {
                                    const flux_simd_row_t *rows3 = (const flux_simd_row_t *)(uintptr_t)l3->data_ptr;
                                    if (rows3 && flux_is_readable_ptr(rows3, sizeof(flux_simd_row_t))) {
                                        elem_t = flux_spy_row_elem_type(&rows3[0]);
                                    }
                                }
                            } else {
                                elem_t = flux_spy_row_elem_type(&rows2[0]);
                            }
                        }
                    }
                } else {
                    elem_t = flux_spy_row_elem_type(&rows1[0]);
                }
            }
        }
        if (l1 && l1->kind == 1) {
            alloc_str = flux_set_to_str((void *)(uintptr_t)val_bits);
        } else {
            alloc_str = flux_list_to_str((void *)(uintptr_t)val_bits);
        }
        const char *fmt_v = alloc_str ? alloc_str : "[]";
        printf("├─ 📦 DADOS: %s | Rank %lld (Tensor[%s])\n", fmt_v, (long long)rk, shp);
        printf("├─ 🧠 TIPAGEM: Tensor[%s] of %s", shp, elem_t);
    } else {
        char num_buf[64];
        const char *t_lbl = "None";
        const char *fmt_s = "None";
        if (eff_kind == 1) {
            t_lbl = "Int64";
            snprintf(num_buf, sizeof(num_buf), "%lld", (long long)val_bits);
            fmt_s = num_buf;
        } else if (eff_kind == 2) {
            t_lbl = "Float64";
            double dv = 0.0;
            memcpy(&dv, &val_bits, sizeof(double));
            alloc_str = flux_float_to_str(dv);
            fmt_s = alloc_str ? alloc_str : "0.0";
        } else if (eff_kind == 3) {
            t_lbl = "String";
            const char *sp = (const char *)vp;
            fmt_s = (sp && flux_is_readable_ptr(sp, 1)) ? sp : "";
        } else if (eff_kind == 7) {
            t_lbl = "Bool";
            fmt_s = val_bits ? "true" : "false";
        } else if (eff_kind == 9) {
            t_lbl = "Complex";
            alloc_str = flux_complex_to_str((void *)(uintptr_t)val_bits);
            fmt_s = alloc_str ? alloc_str : "0.0 + 0.0i";
        } else if (eff_kind == 5) {
            t_lbl = "Map";
            alloc_str = flux_map_to_str((void *)(uintptr_t)val_bits);
            fmt_s = alloc_str ? alloc_str : "{}";
        }
        printf("├─ 📦 DADOS: %s | Rank 0 (Escalar)\n", fmt_s);
        printf("├─ 🧠 TIPAGEM: %s", t_lbl);
    }

    if (flags & 2) {
        printf("\n│  └─ Aviso de Operação: Promoção Automática (Widening) detetada.");
    }
    if (flags & 1) {
        printf("\n├─ ⚡ HARDWARE DISPATCH: CPU (Pipeline de Dataflow)\n");
    } else {
        printf("\n├─ ⚡ HARDWARE DISPATCH: CPU (ALU Escalar padrão)\n");
    }
    printf("└─ 💾 MEMÓRIA: Liveness Out-Degree = %lld\n", (long long)liveness_deg);
    if (liveness_deg > 0) {
        printf("   └─ Ação Pendente: Memória será preservada após a leitura (regra de imutabilidade).\n");
    } else {
        printf("   └─ Ação Pendente: Memória será reciclada após o escopo.\n");
    }
    fflush(stdout);
    if (alloc_str) {
        free(alloc_str);
    }
}

double flux_cast_special_float(double val, int64_t type_id) {
    if (type_id == 1 || type_id == 2) {
        /* fp8_e4m3 or fp8_e5m2 */
        if (val > 0.875 && val < 1.125) return 1.0;
        if (val < -0.875 && val > -1.125) return -1.0;
        return val;
    }
    if (type_id == 3) {
        /* bf16_e8m7 */
        float f = (float)val;
        uint32_t u;
        memcpy(&u, &f, 4);
        u += 0x8000;
        u &= 0xFFFF0000;
        float out;
        memcpy(&out, &u, 4);
        return (double)out;
    }
    if (type_id == 4) {
        /* tf32_e8m10 */
        float f = (float)val;
        uint32_t u;
        memcpy(&u, &f, 4);
        u += 0x1000;
        u &= ~0x1FFF;
        float out;
        memcpy(&out, &u, 4);
        return (double)out;
    }
    if (type_id == 5) {
        /* float16 (IEEE 754 half-precision, round-to-nearest-even) */
        float f = (float)val;
        uint32_t x;
        memcpy(&x, &f, 4);
        uint32_t sign = (x >> 31) & 1;
        uint32_t abs_x = x & 0x7FFFFFFFu;
        /* Round to nearest even at bit 13 */
        uint32_t lsb = (abs_x >> 13) & 1u;
        uint32_t round_add = 0x00000FFFu + lsb;
        abs_x += round_add;
        int32_t exp = (int32_t)((abs_x >> 23) & 0xFF) - 127 + 15;
        uint32_t mant = (abs_x >> 13) & 0x3FF;
        if (exp <= 0) return 0.0;
        if (exp >= 31) { exp = 31; mant = 0; }
        uint16_t h = (uint16_t)((sign << 15) | (exp << 10) | mant);
        uint32_t out_sign = (h >> 15) & 1;
        uint32_t out_exp = (h >> 10) & 0x1F;
        uint32_t out_mant = h & 0x3FF;
        uint32_t out_x;
        if (out_exp == 0) {
            out_x = out_sign << 31;
        } else if (out_exp == 31) {
            out_x = (out_sign << 31) | (0xFF << 23) | (out_mant << 13);
        } else {
            out_x = (out_sign << 31) | ((out_exp - 15 + 127) << 23) | (out_mant << 13);
        }
        float out_f;
        memcpy(&out_f, &out_x, 4);
        return (double)out_f;
    }
    if (type_id == 6) {
        /* float32 */
        return (double)(float)val;
    }
    return val;
}

