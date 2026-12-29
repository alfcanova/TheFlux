//! C-ABI compatible allocator & formatting helpers for FFI boundaries.
//!
//! On Windows MSVC, Rust's default `System` allocator uses `HeapAlloc`, which is
//! NOT compatible with UCRT `free()`. Every pointer returned across `extern "C"`
//! that callers may pass to C `free()` is allocated via these C `malloc`/`calloc`/`realloc`
//! wrappers so heap ownership is 100% consistent on every platform.

use std::ffi::{c_char, c_int, c_void};
use std::ptr;

extern "C" {
    pub fn malloc(size: usize) -> *mut c_void;
    pub fn calloc(nmemb: usize, size: usize) -> *mut c_void;
    pub fn realloc(ptr: *mut c_void, size: usize) -> *mut c_void;
    pub fn free(ptr: *mut c_void);
    pub fn strlen(s: *const c_char) -> usize;
    pub fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
}

/// Core Flux dynamic type tags (`#[repr(C)]` matching `runtime/include/flux/types.h`).
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FluxTypeTag {
    Nil = 0,
    Bool = 1,
    Int64 = 2,
    Float64 = 3,
    String = 4,
    List = 5,
    Map = 6,
    Set = 7,
    Tensor = 8,
    Struct = 9,
    Complex = 10,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct FluxComplexVal {
    pub re: f64,
    pub im: f64,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union FluxValueAs {
    pub bval: bool,
    pub ival: i64,
    pub fval: f64,
    pub sval: *mut c_char,
    pub pval: *mut c_void,
    pub cval: FluxComplexVal,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct FluxValue {
    pub tag: FluxTypeTag,
    pub as_: FluxValueAs,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FluxSimdRow {
    pub tag: i64,
    pub val: i64,
    pub sval: i64,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct FluxSimdList {
    pub len: i64,
    pub cap: i64,
    pub tag: i64,
    pub data_ptr: i64,
    pub kind: i64,
}

/// Allocate a NUL-terminated C string via C `malloc`.
pub unsafe fn c_malloc_bytes(bytes: &[u8]) -> *mut c_char {
    let n = bytes.len();
    let p = malloc(n + 1) as *mut u8;
    if p.is_null() {
        return ptr::null_mut();
    }
    if n > 0 {
        ptr::copy_nonoverlapping(bytes.as_ptr(), p, n);
    }
    *p.add(n) = 0;
    p as *mut c_char
}

#[inline]
pub unsafe fn c_malloc_str(s: &str) -> *mut c_char {
    c_malloc_bytes(s.as_bytes())
}

pub unsafe fn c_strdup_ptr(s: *const c_char) -> *mut c_char {
    if s.is_null() {
        return c_malloc_bytes(b"");
    }
    let n = strlen(s);
    let p = malloc(n + 1) as *mut u8;
    if p.is_null() {
        return ptr::null_mut();
    }
    ptr::copy_nonoverlapping(s as *const u8, p, n + 1);
    p as *mut c_char
}

#[inline]
pub unsafe fn c_bytes_unchecked<'a>(s: *const c_char) -> &'a [u8] {
    if s.is_null() {
        return &[];
    }
    let n = strlen(s);
    std::slice::from_raw_parts(s as *const u8, n)
}

/// C-compatible leading `double` parser (`atof`/`strtod` prefix semantics).
pub fn parse_c_f64(bytes: &[u8]) -> f64 {
    let mut i = 0;
    let n = bytes.len();
    while i < n && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let start = i;
    if i < n && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    // Check inf/nan
    let rem = &bytes[i..];
    if rem.len() >= 8 && rem[..8].eq_ignore_ascii_case(b"infinity") {
        let neg = bytes[start] == b'-';
        return if neg { f64::NEG_INFINITY } else { f64::INFINITY };
    }
    if rem.len() >= 3 && rem[..3].eq_ignore_ascii_case(b"inf") {
        let neg = bytes[start] == b'-';
        return if neg { f64::NEG_INFINITY } else { f64::INFINITY };
    }
    if rem.len() >= 3 && rem[..3].eq_ignore_ascii_case(b"nan") {
        return f64::NAN;
    }
    let mut has_digits = false;
    while i < n && bytes[i].is_ascii_digit() {
        has_digits = true;
        i += 1;
    }
    if i < n && bytes[i] == b'.' {
        i += 1;
        while i < n && bytes[i].is_ascii_digit() {
            has_digits = true;
            i += 1;
        }
    }
    if !has_digits {
        return 0.0;
    }
    if i < n && (bytes[i] == b'e' || bytes[i] == b'E') {
        let exp_mark = i;
        i += 1;
        if i < n && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        let exp_digits_start = i;
        while i < n && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == exp_digits_start {
            i = exp_mark;
        }
    }
    std::str::from_utf8(&bytes[start..i])
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0)
}

/// C-compatible leading `int64` parser (`atoll` prefix semantics).
pub fn parse_c_i64(bytes: &[u8]) -> i64 {
    let mut i = 0;
    let n = bytes.len();
    while i < n && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let mut neg = false;
    if i < n && (bytes[i] == b'+' || bytes[i] == b'-') {
        neg = bytes[i] == b'-';
        i += 1;
    }
    let mut acc: u64 = 0;
    let mut any = false;
    while i < n && bytes[i].is_ascii_digit() {
        any = true;
        acc = acc.wrapping_mul(10).wrapping_add((bytes[i] - b'0') as u64);
        i += 1;
    }
    if !any {
        return 0;
    }
    if neg {
        (acc.wrapping_neg()) as i64
    } else {
        acc as i64
    }
}

/// Pure-Rust `%.*g` formatter matching C `snprintf("%.*g", prec, d)` on Windows & Linux.
pub fn format_c_g(d: f64, prec: usize) -> String {
    if d.is_nan() {
        return "nan".to_string();
    }
    if d.is_infinite() {
        return if d.is_sign_negative() {
            "-inf".to_string()
        } else {
            "inf".to_string()
        };
    }
    let p = prec.max(1);
    let neg = d.is_sign_negative();
    let abs = d.abs();
    if abs == 0.0 {
        return if neg { "-0".to_string() } else { "0".to_string() };
    }
    // Format in scientific notation with (p - 1) fractional digits, e.g. "1.23456789e+03"
    let sci = format!("{:.*e}", p - 1, abs);
    let (mant_str, exp_str) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp_str.parse().unwrap_or(0);

    // Extract raw significant digits (length == p)
    let mut digits = String::with_capacity(p);
    for ch in mant_str.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        }
    }

    let mut out = String::with_capacity(p + 12);
    if neg {
        out.push('-');
    }

    if exp < -4 || exp >= p as i32 {
        // Scientific notation: strip trailing zeros from fractional part
        let trimmed = digits.trim_end_matches('0');
        let bytes = trimmed.as_bytes();
        out.push(bytes[0] as char);
        if bytes.len() > 1 {
            out.push('.');
            out.push_str(&trimmed[1..]);
        }
        out.push('e');
        if exp >= 0 {
            out.push('+');
            if exp < 10 {
                out.push('0');
            }
            out.push_str(&exp.to_string());
        } else {
            out.push('-');
            let aexp = -exp;
            if aexp < 10 {
                out.push('0');
            }
            out.push_str(&aexp.to_string());
        }
    } else {
        // Fixed notation
        if exp < 0 {
            out.push_str("0.");
            for _ in 0..(-exp - 1) {
                out.push('0');
            }
            out.push_str(digits.trim_end_matches('0'));
        } else {
            let int_digits = (exp + 1) as usize;
            if int_digits >= digits.len() {
                out.push_str(&digits);
                for _ in 0..(int_digits - digits.len()) {
                    out.push('0');
                }
            } else {
                out.push_str(&digits[..int_digits]);
                let frac = digits[int_digits..].trim_end_matches('0');
                if !frac.is_empty() {
                    out.push('.');
                    out.push_str(frac);
                }
            }
        }
    }
    out
}
