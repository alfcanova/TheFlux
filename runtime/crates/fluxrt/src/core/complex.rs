//! Complex number runtime operations (`flux_complex_*`, 14 ABI symbols).

use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_str, format_c_g, free, malloc, parse_c_f64};
use std::ffi::{c_char, c_void};
use std::io::{self, Write};
use std::ptr;

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct FluxComplex {
    pub re: f64,
    pub im: f64,
}

fn format_complex_double(mut d: f64) -> String {
    if d.abs() == 0.0 {
        d = 0.0;
    }
    let mut s = format_c_g(d, 9);
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        s.push_str(".0");
    }
    s
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_create(re: f64, im: f64) -> *mut FluxComplex {
    let c = malloc(std::mem::size_of::<FluxComplex>()) as *mut FluxComplex;
    if c.is_null() {
        return ptr::null_mut();
    }
    (*c).re = if re.abs() == 0.0 { 0.0 } else { re };
    (*c).im = if im.abs() == 0.0 { 0.0 } else { im };
    c
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_get_real(c: *const FluxComplex) -> f64 {
    if c.is_null() { 0.0 } else { (*c).re }
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_get_imag(c: *const FluxComplex) -> f64 {
    if c.is_null() { 0.0 } else { (*c).im }
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_from_str(s: *const c_char) -> *mut FluxComplex {
    if s.is_null() || *s == 0 {
        return flux_complex_create(0.0, 0.0);
    }
    let raw = String::from_utf8_lossy(c_bytes_unchecked(s));
    let mut compact = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if !ch.is_ascii_whitespace() {
            compact.push(if ch == ',' { '.' } else { ch });
        }
    }
    if compact.is_empty() {
        return flux_complex_create(0.0, 0.0);
    }
    if matches!(compact.as_str(), "i" | "+i" | "j" | "+j" | "I" | "+I" | "J" | "+J") {
        return flux_complex_create(0.0, 1.0);
    }
    if matches!(compact.as_str(), "-i" | "-j" | "-I" | "-J") {
        return flux_complex_create(0.0, -1.0);
    }

    let b = compact.as_bytes();
    let mut op_idx: Option<usize> = None;
    for i in 1..b.len() {
        if (b[i] == b'+' || b[i] == b'-') && b[i - 1] != b'e' && b[i - 1] != b'E' {
            op_idx = Some(i);
            break;
        }
    }

    if let Some(pos) = op_idx {
        let left = &compact[..pos];
        let sign = b[pos];
        let right = &compact[pos + 1..];
        let re = left.parse::<f64>().unwrap_or_else(|_| parse_c_f64(left.as_bytes()));
        let im = if matches!(right, "i" | "j" | "I" | "J") {
            if sign == b'-' { -1.0 } else { 1.0 }
        } else {
            let num_part = right.trim_end_matches(['i', 'j', 'I', 'J']);
            let mag = num_part
                .parse::<f64>()
                .unwrap_or_else(|_| parse_c_f64(num_part.as_bytes()));
            if sign == b'-' { -mag } else { mag }
        };
        flux_complex_create(re, im)
    } else if compact.ends_with(['i', 'j', 'I', 'J']) {
        let num_part = compact.trim_end_matches(['i', 'j', 'I', 'J']);
        let im = num_part
            .parse::<f64>()
            .unwrap_or_else(|_| parse_c_f64(num_part.as_bytes()));
        flux_complex_create(0.0, im)
    } else {
        let re = compact
            .parse::<f64>()
            .unwrap_or_else(|_| parse_c_f64(compact.as_bytes()));
        flux_complex_create(re, 0.0)
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_add(
    a: *const FluxComplex,
    b: *const FluxComplex,
) -> *mut FluxComplex {
    let (ra, ia) = if a.is_null() { (0.0, 0.0) } else { ((*a).re, (*a).im) };
    let (rb, ib) = if b.is_null() { (0.0, 0.0) } else { ((*b).re, (*b).im) };
    flux_complex_create(ra + rb, ia + ib)
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_sub(
    a: *const FluxComplex,
    b: *const FluxComplex,
) -> *mut FluxComplex {
    let (ra, ia) = if a.is_null() { (0.0, 0.0) } else { ((*a).re, (*a).im) };
    let (rb, ib) = if b.is_null() { (0.0, 0.0) } else { ((*b).re, (*b).im) };
    flux_complex_create(ra - rb, ia - ib)
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_mul(
    a: *const FluxComplex,
    b: *const FluxComplex,
) -> *mut FluxComplex {
    let (ra, ia) = if a.is_null() { (0.0, 0.0) } else { ((*a).re, (*a).im) };
    let (rb, ib) = if b.is_null() { (0.0, 0.0) } else { ((*b).re, (*b).im) };
    flux_complex_create(ra * rb - ia * ib, ra * ib + ia * rb)
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_mul_real(
    a: *const FluxComplex,
    re: f64,
) -> *mut FluxComplex {
    let (ra, ia) = if a.is_null() { (0.0, 0.0) } else { ((*a).re, (*a).im) };
    flux_complex_create(ra * re, ia * re)
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_real_mul(
    re: f64,
    b: *const FluxComplex,
) -> *mut FluxComplex {
    let (rb, ib) = if b.is_null() { (0.0, 0.0) } else { ((*b).re, (*b).im) };
    flux_complex_create(re * rb, re * ib)
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_add_real(
    re: f64,
    b: *const FluxComplex,
) -> *mut FluxComplex {
    let (rb, ib) = if b.is_null() { (0.0, 0.0) } else { ((*b).re, (*b).im) };
    flux_complex_create(re + rb, ib)
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_real_add(
    a: *const FluxComplex,
    re: f64,
) -> *mut FluxComplex {
    let (ra, ia) = if a.is_null() { (0.0, 0.0) } else { ((*a).re, (*a).im) };
    flux_complex_create(ra + re, ia)
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_neg(a: *const FluxComplex) -> *mut FluxComplex {
    let (ra, ia) = if a.is_null() { (0.0, 0.0) } else { ((*a).re, (*a).im) };
    flux_complex_create(-ra, -ia)
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_to_str(a: *const FluxComplex) -> *mut c_char {
    if a.is_null() {
        return c_malloc_str("0.0 + 0.0i");
    }
    let re_s = format_complex_double((*a).re);
    let im = (*a).im;
    let formatted = if im < 0.0 {
        let im_s = format_complex_double(-im);
        format!("{} - {}i", re_s, im_s)
    } else {
        let im_s = format_complex_double(im);
        format!("{} + {}i", re_s, im_s)
    };
    c_malloc_str(&formatted)
}

#[no_mangle]
pub unsafe extern "C" fn flux_complex_print(a: *const FluxComplex) {
    let s = flux_complex_to_str(a);
    if !s.is_null() {
        let bytes = c_bytes_unchecked(s);
        let mut out = io::stdout().lock();
        let _ = out.write_all(bytes);
        let _ = out.write_all(b"\n");
        let _ = out.flush();
        free(s as *mut c_void);
    }
}
