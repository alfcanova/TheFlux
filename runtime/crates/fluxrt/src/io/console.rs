//! Interactive typed console stdin (`flux_runtime_input*`, 11 ABI symbols).

use crate::core::complex::flux_complex_create;
use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_bytes, c_malloc_str, parse_c_f64};
use crate::sys::time::{flux_std_datetime_parse_iso, flux_std_datetime_to_iso};
use std::ffi::{c_char, c_int, c_void};
use std::io::{self, BufRead, Write};
use std::ptr;

const ANSI_GRAY: &str = "\x1b[90m";
const ANSI_RESET: &str = "\x1b[0m";

fn is_int_type(t: &str) -> bool {
    t.starts_with("int")
}
fn is_uint_type(t: &str) -> bool {
    t.starts_with("uint")
}
fn is_float_type(t: &str) -> bool {
    t.starts_with("float") || t.starts_with("fp8") || t == "bf16_e8m7" || t == "tf32_e8m10"
}
fn is_complex_type(t: &str) -> bool {
    t.starts_with("complex")
}

fn type_retry_message(t: &str) -> &'static str {
    if is_int_type(t) || is_uint_type(t) {
        return "Digite um inteiro, como: 35";
    }
    if is_float_type(t) {
        return "Digite um float, como: 19.99";
    }
    if is_complex_type(t) {
        return "Digite um complexo, como: 3+4i";
    }
    if t == "char" {
        return "Digite um caractere, como: a";
    }
    if t == "bool" {
        return "Digite um bool, como: true/false";
    }
    if t == "datetime" {
        return "Digite um date, como: 2026-08-29T12:00:00Z";
    }
    "Digite um texto, como: Olá mundo"
}

fn parse_signed(line: &str) -> Option<i64> {
    let s = line.trim();
    if s.is_empty() {
        return None;
    }
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return i64::from_str_radix(hex, 16).ok();
    }
    if let Some(hex) = s.strip_prefix("-0x").or_else(|| s.strip_prefix("-0X")) {
        return i64::from_str_radix(hex, 16).ok().map(|v| -v);
    }
    s.parse::<i64>().ok()
}

fn parse_unsigned(line: &str) -> Option<u64> {
    let s = line.trim();
    if s.is_empty() || s.starts_with('-') {
        return None;
    }
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return u64::from_str_radix(hex, 16).ok();
    }
    s.parse::<u64>().ok()
}

fn int_in_range(t: &str, v: i64) -> bool {
    match t {
        "int8" => (-128..=127).contains(&v),
        "int16" => (-32768..=32767).contains(&v),
        "int32" => (-2_147_483_648..=2_147_483_647).contains(&v),
        "uint8" => (0..=255).contains(&v),
        "uint16" => (0..=65535).contains(&v),
        "uint32" => (0..=4_294_967_295).contains(&v),
        _ => true,
    }
}

fn parse_double_strict(line: &str) -> Option<f64> {
    let s = line.trim().replace(',', ".");
    if s.is_empty() {
        return None;
    }
    s.parse::<f64>().ok()
}

fn parse_complex_strict(line: &str) -> Option<(f64, f64)> {
    let compact: String = line
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| if c == ',' { '.' } else { c })
        .collect();
    if compact.is_empty() {
        return None;
    }
    if matches!(compact.as_str(), "i" | "+i" | "j" | "+j") {
        return Some((0.0, 1.0));
    }
    if matches!(compact.as_str(), "-i" | "-j") {
        return Some((0.0, -1.0));
    }
    // Parse leading number
    let bytes = compact.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let mut has_digits = false;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        has_digits = true;
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            has_digits = true;
            i += 1;
        }
    }
    if !has_digits {
        return None;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mark = i;
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        let d0 = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == d0 {
            i = mark;
        }
    }
    let a = parse_c_f64(&bytes[..i]);
    let rest = &compact[i..];
    if rest.is_empty() {
        return Some((a, 0.0));
    }
    if matches!(rest, "i" | "j" | "I" | "J") {
        return Some((0.0, a));
    }
    if let Some(sign) = rest.chars().next().filter(|&c| c == '+' || c == '-') {
        let tail = &rest[1..];
        let imag_part = tail
            .strip_suffix(['i', 'j', 'I', 'J'])?;
        let b = if imag_part.is_empty() {
            1.0
        } else {
            imag_part.parse::<f64>().ok()?
        };
        return Some((a, if sign == '-' { -b } else { b }));
    }
    None
}

fn validate_iso_prefix(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 19 {
        return false;
    }
    let parts_ok = b[4] == b'-' && b[7] == b'-' && b[10] == b'T' && b[13] == b':' && b[16] == b':';
    if !parts_ok {
        return false;
    }
    let mo: i32 = match s[5..7].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };
    let d: i32 = match s[8..10].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };
    let h: i32 = match s[11..13].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };
    let mi: i32 = match s[14..16].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };
    let sec: i32 = match s[17..19].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };
    (1..=12).contains(&mo)
        && (1..=31).contains(&d)
        && (0..=23).contains(&h)
        && (0..=59).contains(&mi)
        && (0..=60).contains(&sec)
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_input(
    prompt: *const c_char,
    type_name: *const c_char,
    out: *mut c_void,
) {
    let t_str = if type_name.is_null() {
        "string".to_string()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(type_name)).into_owned()
    };
    let t = t_str.as_str();
    let mut first = true;
    let stdin = io::stdin();
    let mut line = String::new();

    loop {
        if !prompt.is_null() && *prompt != 0 && first {
            let mut stdout = io::stdout().lock();
            let _ = stdout.write_all(c_bytes_unchecked(prompt));
            let _ = stdout.flush();
        }
        first = false;
        line.clear();
        let _ = stdin.lock().read_line(&mut line);
        let trimmed = line.trim_end_matches(['\r', '\n']);

        if is_int_type(t) {
            if let Some(v) = parse_signed(trimmed) {
                if int_in_range(t, v) {
                    match t {
                        "int8" => *(out as *mut i8) = v as i8,
                        "int16" => *(out as *mut i16) = v as i16,
                        "int32" => *(out as *mut i32) = v as i32,
                        _ => *(out as *mut i64) = v,
                    }
                    return;
                }
            }
        } else if is_uint_type(t) {
            if let Some(v) = parse_unsigned(trimmed) {
                if int_in_range(t, v as i64) {
                    match t {
                        "uint8" => *(out as *mut u8) = v as u8,
                        "uint16" => *(out as *mut u16) = v as u16,
                        "uint32" => *(out as *mut u32) = v as u32,
                        _ => *(out as *mut u64) = v,
                    }
                    return;
                }
            }
        } else if is_float_type(t) {
            if let Some(d) = parse_double_strict(trimmed) {
                if t == "float32" {
                    *(out as *mut f32) = d as f32;
                } else {
                    *(out as *mut f64) = d;
                }
                return;
            }
        } else if is_complex_type(t) {
            if let Some((re, im)) = parse_complex_strict(trimmed) {
                let c = out as *mut f64;
                *c = re;
                *c.add(1) = im;
                return;
            }
        } else if t == "char" {
            let mut chars = trimmed.chars();
            if let (Some(ch), None) = (chars.next(), chars.next()) {
                *(out as *mut c_int) = ch as c_int;
                return;
            }
        } else if t == "bool" {
            if trimmed == "true" || trimmed == "verdadeiro" {
                *(out as *mut c_char) = 1;
                return;
            }
            if trimmed == "false" || trimmed == "falso" {
                *(out as *mut c_char) = 0;
                return;
            }
        } else if t == "datetime" {
            if validate_iso_prefix(trimmed) {
                let mut z = trimmed.as_bytes().to_vec();
                z.push(0);
                *(out as *mut i64) = flux_std_datetime_parse_iso(z.as_ptr() as *const c_char);
                return;
            }
        } else {
            let copy = c_malloc_bytes(trimmed.as_bytes());
            if !copy.is_null() {
                *(out as *mut *mut c_char) = copy;
            }
            return;
        }

        let mut stdout = io::stdout().lock();
        let _ = writeln!(stdout, "{}{}{}", ANSI_GRAY, type_retry_message(t), ANSI_RESET);
        let _ = stdout.flush();
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_input_i64(
    prompt: *const c_char,
    type_name: *const c_char,
) -> i64 {
    let mut v: i64 = 0;
    let tn = if type_name.is_null() {
        b"int64\0".as_ptr() as *const c_char
    } else {
        type_name
    };
    flux_runtime_input(prompt, tn, &mut v as *mut i64 as *mut c_void);
    v
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_input_f64(
    prompt: *const c_char,
    type_name: *const c_char,
) -> f64 {
    let mut v: f64 = 0.0;
    let tn = if type_name.is_null() {
        b"float64\0".as_ptr() as *const c_char
    } else {
        type_name
    };
    flux_runtime_input(prompt, tn, &mut v as *mut f64 as *mut c_void);
    v
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_input_f32(
    prompt: *const c_char,
    type_name: *const c_char,
) -> f32 {
    let mut v: f32 = 0.0;
    let tn = if type_name.is_null() {
        b"float32\0".as_ptr() as *const c_char
    } else {
        type_name
    };
    flux_runtime_input(prompt, tn, &mut v as *mut f32 as *mut c_void);
    v
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_input_i32(
    prompt: *const c_char,
    type_name: *const c_char,
) -> i32 {
    let mut v: i32 = 0;
    let tn = if type_name.is_null() {
        b"int32\0".as_ptr() as *const c_char
    } else {
        type_name
    };
    flux_runtime_input(prompt, tn, &mut v as *mut i32 as *mut c_void);
    v
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_input_bool(
    prompt: *const c_char,
    type_name: *const c_char,
) -> bool {
    let mut v: c_char = 0;
    let tn = if type_name.is_null() {
        b"bool\0".as_ptr() as *const c_char
    } else {
        type_name
    };
    flux_runtime_input(prompt, tn, &mut v as *mut c_char as *mut c_void);
    v != 0
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_input_char(
    prompt: *const c_char,
    type_name: *const c_char,
) -> c_char {
    let mut v: c_int = 0;
    let tn = if type_name.is_null() {
        b"char\0".as_ptr() as *const c_char
    } else {
        type_name
    };
    flux_runtime_input(prompt, tn, &mut v as *mut c_int as *mut c_void);
    v as c_char
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_input_string(
    prompt: *const c_char,
    type_name: *const c_char,
) -> *mut c_char {
    let mut v: *mut c_char = ptr::null_mut();
    let tn = if type_name.is_null() {
        b"string\0".as_ptr() as *const c_char
    } else {
        type_name
    };
    flux_runtime_input(prompt, tn, &mut v as *mut *mut c_char as *mut c_void);
    if v.is_null() {
        c_malloc_str("")
    } else {
        v
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_input_complex(
    prompt: *const c_char,
    type_name: *const c_char,
    re: *mut f64,
    im: *mut f64,
) {
    let mut c = [0.0f64; 2];
    let tn = if type_name.is_null() {
        b"complex\0".as_ptr() as *const c_char
    } else {
        type_name
    };
    flux_runtime_input(prompt, tn, c.as_mut_ptr() as *mut c_void);
    if !re.is_null() {
        *re = c[0];
    }
    if !im.is_null() {
        *im = c[1];
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_input_complex_obj(
    prompt: *const c_char,
    type_name: *const c_char,
) -> *mut c_void {
    let mut re = 0.0;
    let mut im = 0.0;
    flux_runtime_input_complex(prompt, type_name, &mut re, &mut im);
    flux_complex_create(re, im) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_input_datetime(
    prompt: *const c_char,
    type_name: *const c_char,
) -> *mut c_char {
    let mut ns: i64 = 0;
    let tn = if type_name.is_null() {
        b"datetime\0".as_ptr() as *const c_char
    } else {
        type_name
    };
    flux_runtime_input(prompt, tn, &mut ns as *mut i64 as *mut c_void);
    flux_std_datetime_to_iso(ns)
}
