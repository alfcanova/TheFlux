//! SimdStdLib vector & 2D matrix helpers (`flux_std_simd_*`, 6 ABI symbols).
//! Note: 128-bit integer helpers (__divti3..__umodti3) are provided automatically by Rust compiler_builtins.

use crate::collections::list::flux_list_build;
use crate::collections::map::{flux_map_build, flux_map_get, flux_map_set};
use crate::ffi_alloc::{FluxSimdList, FluxSimdRow};
use std::ffi::{c_char, c_void};

#[inline]
unsafe fn simd_extract_double(lst: *const FluxSimdList, idx: i64) -> f64 {
    if lst.is_null() || idx < 0 || idx >= (*lst).len {
        return 0.0;
    }
    let rows = (*lst).data_ptr as usize as *const FluxSimdRow;
    if rows.is_null() {
        return 0.0;
    }
    let r = *rows.add(idx as usize);
    if r.tag == 3 {
        f64::from_bits(r.val as u64)
    } else {
        r.val as f64
    }
}

#[inline]
unsafe fn simd_insert_double(lst: *mut FluxSimdList, idx: i64, mut d: f64, is_f32: i64) {
    if lst.is_null() || idx < 0 || idx >= (*lst).len {
        return;
    }
    let rows = (*lst).data_ptr as usize as *mut FluxSimdRow;
    if rows.is_null() {
        return;
    }
    if is_f32 != 0 {
        d = (d as f32) as f64;
    }
    let r = rows.add(idx as usize);
    (*r).tag = 3;
    (*r).val = d.to_bits() as i64;
    (*r).sval = 0;
}

#[inline]
unsafe fn simd_insert_int(lst: *mut FluxSimdList, idx: i64, v: i64) {
    if lst.is_null() || idx < 0 || idx >= (*lst).len {
        return;
    }
    let rows = (*lst).data_ptr as usize as *mut FluxSimdRow;
    if rows.is_null() {
        return;
    }
    let r = rows.add(idx as usize);
    (*r).tag = 2;
    (*r).val = v;
    (*r).sval = 0;
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_simd_vector_binop(
    a: *mut c_void,
    b: *mut c_void,
    op: i64,
    is_f32: i64,
) -> *mut c_void {
    let la = a as *const FluxSimdList;
    let lb = b as *const FluxSimdList;
    let na = if la.is_null() { 0 } else { (*la).len };
    let nb = if lb.is_null() { 0 } else { (*lb).len };
    let n = na.min(nb);
    let out = flux_list_build(n, 3) as *mut FluxSimdList;
    for i in 0..n {
        let va = simd_extract_double(la, i);
        let vb = simd_extract_double(lb, i);
        let res = match op {
            0 => va + vb,
            1 => va - vb,
            2 => va * vb,
            3 => if vb != 0.0 { va / vb } else { 0.0 },
            _ => va + vb,
        };
        simd_insert_double(out, i, res, is_f32);
    }
    out as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_simd_dot_product(
    a: *mut c_void,
    b: *mut c_void,
    is_f32: i64,
) -> f64 {
    let la = a as *const FluxSimdList;
    let lb = b as *const FluxSimdList;
    let na = if la.is_null() { 0 } else { (*la).len };
    let nb = if lb.is_null() { 0 } else { (*lb).len };
    let n = na.min(nb);
    let mut total = 0.0;
    for i in 0..n {
        total += simd_extract_double(la, i) * simd_extract_double(lb, i);
    }
    if is_f32 != 0 { (total as f32) as f64 } else { total }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_simd_vector_sum(a: *mut c_void, is_f32: i64) -> f64 {
    let la = a as *const FluxSimdList;
    let n = if la.is_null() { 0 } else { (*la).len };
    let mut total = 0.0;
    for i in 0..n {
        total += simd_extract_double(la, i);
    }
    if is_f32 != 0 { (total as f32) as f64 } else { total }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_simd_vector_clamp(
    a: *mut c_void,
    min_v: f64,
    max_v: f64,
    is_f32: i64,
) -> *mut c_void {
    let la = a as *const FluxSimdList;
    let n = if la.is_null() { 0 } else { (*la).len };
    let out = flux_list_build(n, 3) as *mut FluxSimdList;
    for i in 0..n {
        let mut val = simd_extract_double(la, i);
        if val < min_v {
            val = min_v;
        }
        if val > max_v {
            val = max_v;
        }
        simd_insert_double(out, i, val, is_f32);
    }
    out as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_simd_select(
    mask: *mut c_void,
    a: *mut c_void,
    b: *mut c_void,
    is_f32: i64,
) -> *mut c_void {
    let lm = mask as *const FluxSimdList;
    let la = a as *const FluxSimdList;
    let lb = b as *const FluxSimdList;
    let nm = if lm.is_null() { 0 } else { (*lm).len };
    let na = if la.is_null() { 0 } else { (*la).len };
    let nb = if lb.is_null() { 0 } else { (*lb).len };
    let n = nm.min(na).min(nb);
    let out = flux_list_build(n, 3) as *mut FluxSimdList;
    let mrows = if lm.is_null() {
        std::ptr::null()
    } else {
        (*lm).data_ptr as usize as *const FluxSimdRow
    };
    for i in 0..n {
        let cond = !mrows.is_null() && (*mrows.add(i as usize)).val != 0;
        let val = if cond {
            simd_extract_double(la, i)
        } else {
            simd_extract_double(lb, i)
        };
        simd_insert_double(out, i, val, is_f32);
    }
    out as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_simd_matrix_mul_2d(
    lhs: *mut c_void,
    rhs: *mut c_void,
    is_f32: i64,
) -> *mut c_void {
    if lhs.is_null() || rhs.is_null() {
        return flux_map_build(0);
    }
    let shape_l = flux_map_get(lhs, b"shape\0".as_ptr() as *const c_char) as usize as *const FluxSimdList;
    let shape_r = flux_map_get(rhs, b"shape\0".as_ptr() as *const c_char) as usize as *const FluxSimdList;
    let data_l = flux_map_get(lhs, b"data\0".as_ptr() as *const c_char) as usize as *const FluxSimdList;
    let data_r = flux_map_get(rhs, b"data\0".as_ptr() as *const c_char) as usize as *const FluxSimdList;

    let sl_rows = if shape_l.is_null() { std::ptr::null() } else { (*shape_l).data_ptr as usize as *const FluxSimdRow };
    let sr_rows = if shape_r.is_null() { std::ptr::null() } else { (*shape_r).data_ptr as usize as *const FluxSimdRow };
    let rows_l = if !sl_rows.is_null() && (*shape_l).len > 0 { (*sl_rows).val } else { 1 };
    let cols_l = if !sl_rows.is_null() && (*shape_l).len > 1 { (*sl_rows.add(1)).val } else { 1 };
    let _rows_r = if !sr_rows.is_null() && (*shape_r).len > 0 { (*sr_rows).val } else { 1 };
    let cols_r = if !sr_rows.is_null() && (*shape_r).len > 1 { (*sr_rows.add(1)).val } else { 1 };

    let total_out = rows_l * cols_r;
    let out_data = flux_list_build(total_out, 3) as *mut FluxSimdList;
    for i in 0..rows_l {
        for j in 0..cols_r {
            let mut sum = 0.0;
            for k in 0..cols_l {
                sum += simd_extract_double(data_l, i * cols_l + k)
                    * simd_extract_double(data_r, k * cols_r + j);
            }
            simd_insert_double(out_data, i * cols_r + j, sum, is_f32);
        }
    }

    let out_shape = flux_list_build(2, 2) as *mut FluxSimdList;
    simd_insert_int(out_shape, 0, rows_l);
    simd_insert_int(out_shape, 1, cols_r);

    let out_strides = flux_list_build(2, 2) as *mut FluxSimdList;
    simd_insert_int(out_strides, 0, cols_r);
    simd_insert_int(out_strides, 1, 1);

    let out_map = flux_map_build(0);
    flux_map_set(out_map, b"ndim\0".as_ptr() as *const c_char, 2, 2);
    flux_map_set(out_map, b"shape\0".as_ptr() as *const c_char, 5, out_shape as usize as i64);
    flux_map_set(out_map, b"strides\0".as_ptr() as *const c_char, 5, out_strides as usize as i64);
    flux_map_set(out_map, b"offset\0".as_ptr() as *const c_char, 2, 1);
    flux_map_set(out_map, b"data\0".as_ptr() as *const c_char, 5, out_data as usize as i64);
    out_map
}
