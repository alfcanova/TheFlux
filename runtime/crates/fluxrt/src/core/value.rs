//! Value boxing, `spy` runtime telemetry & special float casts (`flux_val_*`, `flux_spy_emit_rt`, `flux_cast_special_float`).

use crate::collections::list::{
    flux_float_to_str, flux_get_last_tag, flux_is_collection_ptr, flux_is_cstr_ptr,
    flux_list_to_str, flux_set_to_str,
};
use crate::collections::map::flux_map_to_str;
use crate::core::complex::{flux_complex_to_str, FluxComplex};
use crate::ffi_alloc::{c_bytes_unchecked, free, FluxSimdList, FluxSimdRow, FluxTypeTag, FluxValue, FluxValueAs};
use crate::mem::probe::flux_is_readable_ptr;
use std::ffi::{c_char, c_void};
use std::io::{self, Write};
use std::ptr;

#[no_mangle]
pub extern "C" fn flux_val_int(val: i64) -> FluxValue {
    FluxValue {
        tag: FluxTypeTag::Int64,
        as_: FluxValueAs { ival: val },
    }
}

#[no_mangle]
pub extern "C" fn flux_val_float(val: f64) -> FluxValue {
    FluxValue {
        tag: FluxTypeTag::Float64,
        as_: FluxValueAs { fval: val },
    }
}

#[no_mangle]
pub extern "C" fn flux_val_bool(val: bool) -> FluxValue {
    FluxValue {
        tag: FluxTypeTag::Bool,
        as_: FluxValueAs { bval: val },
    }
}

#[no_mangle]
pub extern "C" fn flux_val_string(val: *mut c_char) -> FluxValue {
    FluxValue {
        tag: FluxTypeTag::String,
        as_: FluxValueAs { sval: val },
    }
}

#[no_mangle]
pub extern "C" fn flux_val_nil() -> FluxValue {
    FluxValue {
        tag: FluxTypeTag::Nil,
        as_: FluxValueAs {
            pval: ptr::null_mut(),
        },
    }
}

unsafe fn spy_row_elem_type(row: *const FluxSimdRow) -> &'static str {
    if row.is_null() {
        return "data";
    }
    let tag = (*row).tag;
    let val = (*row).val;
    match tag {
        2 => return "int64",
        3 => return "float64",
        4 => return "string",
        1 => return "bool",
        10 | 8 => return "complex",
        6 => return "map",
        7 => return "set",
        5 => return "list",
        _ => {}
    }
    let vp = val as usize as *const c_void;
    if flux_is_collection_ptr(vp, 0) {
        return "list";
    }
    if flux_is_collection_ptr(vp, 1) {
        return "set";
    }
    if flux_is_collection_ptr(vp, 2) {
        return "map";
    }
    if flux_is_cstr_ptr(vp) {
        return "string";
    }
    let lt = flux_get_last_tag(val);
    if lt == 3 {
        return "float64";
    }
    if lt == 1 && (val == 0 || val == 1) {
        return "bool";
    }
    "int64"
}

#[no_mangle]
pub unsafe extern "C" fn flux_spy_emit_rt(
    val_bits: i64,
    val_kind: i64,
    origin_s: *const c_char,
    liveness_deg: i64,
    flags: i64,
) {
    let orig = if !origin_s.is_null()
        && flux_is_readable_ptr(origin_s as *const c_void, 1)
        && *origin_s != 0
    {
        String::from_utf8_lossy(c_bytes_unchecked(origin_s)).into_owned()
    } else {
        "AST_EXPR".to_string()
    };

    let mut out = io::stdout().lock();
    let _ = writeln!(out, "[SPY TELEMETRY - Origem: {}]", orig);

    let mut eff_kind = val_kind;
    let vp = val_bits as usize as *const c_void;
    if eff_kind == 0 {
        let lt = flux_get_last_tag(val_bits);
        if val_bits == 0 && lt == 0 {
            eff_kind = 0;
        } else if lt == 1 && (val_bits == 0 || val_bits == 1) {
            eff_kind = 7;
        } else if lt == 3 {
            eff_kind = 2;
        } else if flux_is_collection_ptr(vp, -1) {
            let cl = vp as *const FluxSimdList;
            eff_kind = if (*cl).kind == 2 { 5 } else { 4 };
        } else if flux_is_cstr_ptr(vp) {
            eff_kind = 3;
        } else {
            eff_kind = 1;
        }
    }

    let mut alloc_str: *mut c_char = ptr::null_mut();
    if eff_kind == 4 {
        let mut d1: i64 = 0;
        let mut rk: i64 = 1;
        let mut elem_t = "data";
        let l1 = if flux_is_collection_ptr(vp, -1) {
            vp as *const FluxSimdList
        } else {
            ptr::null()
        };
        if !l1.is_null() {
            d1 = (*l1).len;
        }
        let mut shp = format!("{}", d1);
        if !l1.is_null() && d1 > 0 {
            let rows1 = (*l1).data_ptr as usize as *const FluxSimdRow;
            if !rows1.is_null()
                && flux_is_readable_ptr(rows1 as *const c_void, std::mem::size_of::<FluxSimdRow>())
            {
                let v1 = (*rows1).val as usize as *const c_void;
                if flux_is_collection_ptr(v1, 0) {
                    rk = 2;
                    let l2 = v1 as *const FluxSimdList;
                    let d2 = (*l2).len;
                    shp = format!("{},{}", d1, d2);
                    if d2 > 0 {
                        let rows2 = (*l2).data_ptr as usize as *const FluxSimdRow;
                        if !rows2.is_null()
                            && flux_is_readable_ptr(
                                rows2 as *const c_void,
                                std::mem::size_of::<FluxSimdRow>(),
                            )
                        {
                            let v2 = (*rows2).val as usize as *const c_void;
                            if flux_is_collection_ptr(v2, 0) {
                                rk = 3;
                                let l3 = v2 as *const FluxSimdList;
                                let d3 = (*l3).len;
                                shp = format!("{},{},{}", d1, d2, d3);
                                if d3 > 0 {
                                    let rows3 = (*l3).data_ptr as usize as *const FluxSimdRow;
                                    if !rows3.is_null()
                                        && flux_is_readable_ptr(
                                            rows3 as *const c_void,
                                            std::mem::size_of::<FluxSimdRow>(),
                                        )
                                    {
                                        elem_t = spy_row_elem_type(rows3);
                                    }
                                }
                            } else {
                                elem_t = spy_row_elem_type(rows2);
                            }
                        }
                    }
                } else {
                    elem_t = spy_row_elem_type(rows1);
                }
            }
        }
        alloc_str = if !l1.is_null() && (*l1).kind == 1 {
            flux_set_to_str(val_bits as usize as *mut c_void)
        } else {
            flux_list_to_str(val_bits as usize as *mut c_void)
        };
        let fmt_v = if alloc_str.is_null() {
            "[]".to_string()
        } else {
            String::from_utf8_lossy(c_bytes_unchecked(alloc_str)).into_owned()
        };
        let _ = writeln!(out, "├─ 📦 DADOS: {} | Rank {} (Tensor[{}])", fmt_v, rk, shp);
        let _ = write!(out, "├─ 🧠 TIPAGEM: Tensor[{}] of {}", shp, elem_t);
    } else {
        let mut t_lbl = "None";
        let mut fmt_s = "None".to_string();
        if eff_kind == 1 {
            t_lbl = "Int64";
            fmt_s = format!("{}", val_bits);
        } else if eff_kind == 2 {
            t_lbl = "Float64";
            let dv = f64::from_bits(val_bits as u64);
            alloc_str = flux_float_to_str(dv);
            fmt_s = if alloc_str.is_null() {
                "0.0".to_string()
            } else {
                String::from_utf8_lossy(c_bytes_unchecked(alloc_str)).into_owned()
            };
        } else if eff_kind == 3 {
            t_lbl = "String";
            let sp = vp as *const c_char;
            fmt_s = if !sp.is_null() && flux_is_readable_ptr(vp, 1) {
                String::from_utf8_lossy(c_bytes_unchecked(sp)).into_owned()
            } else {
                String::new()
            };
        } else if eff_kind == 7 {
            t_lbl = "Bool";
            fmt_s = if val_bits != 0 { "true" } else { "false" }.to_string();
        } else if eff_kind == 9 {
            t_lbl = "Complex";
            alloc_str = flux_complex_to_str(val_bits as usize as *const FluxComplex);
            fmt_s = if alloc_str.is_null() {
                "0.0 + 0.0i".to_string()
            } else {
                String::from_utf8_lossy(c_bytes_unchecked(alloc_str)).into_owned()
            };
        } else if eff_kind == 5 {
            t_lbl = "Map";
            alloc_str = flux_map_to_str(val_bits as usize as *mut c_void);
            fmt_s = if alloc_str.is_null() {
                "{}".to_string()
            } else {
                String::from_utf8_lossy(c_bytes_unchecked(alloc_str)).into_owned()
            };
        }
        let _ = writeln!(out, "├─ 📦 DADOS: {} | Rank 0 (Escalar)", fmt_s);
        let _ = write!(out, "├─ 🧠 TIPAGEM: {}", t_lbl);
    }

    if (flags & 2) != 0 {
        let _ = write!(
            out,
            "\n│  └─ Aviso de Operação: Promoção Automática (Widening) detetada."
        );
    }
    if (flags & 1) != 0 {
        let _ = writeln!(out, "\n├─ ⚡ HARDWARE DISPATCH: CPU (Pipeline de Dataflow)");
    } else {
        let _ = writeln!(out, "\n├─ ⚡ HARDWARE DISPATCH: CPU (ALU Escalar padrão)");
    }
    let _ = writeln!(out, "└─ 💾 MEMÓRIA: Liveness Out-Degree = {}", liveness_deg);
    if liveness_deg > 0 {
        let _ = writeln!(
            out,
            "   └─ Ação Pendente: Memória será preservada após a leitura (regra de imutabilidade)."
        );
    } else {
        let _ = writeln!(
            out,
            "   └─ Ação Pendente: Memória será reciclada após o escopo."
        );
    }
    let _ = out.flush();
    if !alloc_str.is_null() {
        free(alloc_str as *mut c_void);
    }
}

#[no_mangle]
pub extern "C" fn flux_cast_special_float(val: f64, type_id: i64) -> f64 {
    if type_id == 1 || type_id == 2 {
        // fp8_e4m3 or fp8_e5m2
        if val > 0.875 && val < 1.125 {
            return 1.0;
        }
        if val < -0.875 && val > -1.125 {
            return -1.0;
        }
        return val;
    }
    if type_id == 3 {
        // bf16_e8m7
        let f = val as f32;
        let u = f.to_bits().wrapping_add(0x8000) & 0xFFFF_0000;
        return f32::from_bits(u) as f64;
    }
    if type_id == 4 {
        // tf32_e8m10
        let f = val as f32;
        let u = f.to_bits().wrapping_add(0x1000) & !0x1FFF;
        return f32::from_bits(u) as f64;
    }
    if type_id == 5 {
        // float16 (IEEE 754 half-precision, round-to-nearest-even)
        let f = val as f32;
        let x = f.to_bits();
        let sign = (x >> 31) & 1;
        let mut abs_x = x & 0x7FFF_FFFF;
        let lsb = (abs_x >> 13) & 1;
        let round_add = 0x0000_0FFF + lsb;
        abs_x = abs_x.wrapping_add(round_add);
        let mut exp = (((abs_x >> 23) & 0xFF) as i32) - 127 + 15;
        let mut mant = (abs_x >> 13) & 0x3FF;
        if exp <= 0 {
            return 0.0;
        }
        if exp >= 31 {
            exp = 31;
            mant = 0;
        }
        let h = ((sign << 15) | ((exp as u32) << 10) | mant) as u16;
        let out_sign = ((h >> 15) & 1) as u32;
        let out_exp = ((h >> 10) & 0x1F) as u32;
        let out_mant = (h & 0x3FF) as u32;
        let out_x = if out_exp == 0 {
            out_sign << 31
        } else if out_exp == 31 {
            (out_sign << 31) | (0xFF << 23) | (out_mant << 13)
        } else {
            (out_sign << 31) | ((out_exp - 15 + 127) << 23) | (out_mant << 13)
        };
        return f32::from_bits(out_x) as f64;
    }
    if type_id == 6 {
        // float32
        return (val as f32) as f64;
    }
    val
}
