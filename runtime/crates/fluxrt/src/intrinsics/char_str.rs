//! Char, String helpers & Crypto dummy (`std_char` 8 + `std_string` 5 + `std_crypto_hash` 1 = 14 ABI symbols).

use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_bytes, c_malloc_str};
use std::ffi::c_char;

#[no_mangle]
pub extern "C" fn flux_std_char_is_digit(c: i64) -> i64 {
    if (0..=255).contains(&c) && (c as u8).is_ascii_digit() { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_char_is_alpha(c: i64) -> i64 {
    if (0..=255).contains(&c) && (c as u8).is_ascii_alphabetic() { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_char_is_alphanumeric(c: i64) -> i64 {
    if (0..=255).contains(&c) && (c as u8).is_ascii_alphanumeric() { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_char_is_whitespace(c: i64) -> i64 {
    if (0..=255).contains(&c) && matches!(c as u8, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn flux_std_char_to_lower(c: i64) -> i64 {
    if (0..=255).contains(&c) {
        (c as u8).to_ascii_lowercase() as i64
    } else {
        c
    }
}

#[no_mangle]
pub extern "C" fn flux_std_char_to_upper(c: i64) -> i64 {
    if (0..=255).contains(&c) {
        (c as u8).to_ascii_uppercase() as i64
    } else {
        c
    }
}

#[no_mangle]
pub extern "C" fn flux_std_char_to_int(c: i64) -> i64 {
    if (b'0' as i64..=b'9' as i64).contains(&c) {
        c - (b'0' as i64)
    } else {
        -1
    }
}

#[no_mangle]
pub extern "C" fn flux_std_char_from_int(v: i64) -> i64 {
    if (0..=9).contains(&v) {
        (b'0' as i64) + v
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_string_to_lower(s: *const c_char) -> *mut c_char {
    if s.is_null() {
        return c_malloc_str("");
    }
    let out: Vec<u8> = c_bytes_unchecked(s).iter().map(|b| b.to_ascii_lowercase()).collect();
    c_malloc_bytes(&out)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_string_to_upper(s: *const c_char) -> *mut c_char {
    if s.is_null() {
        return c_malloc_str("");
    }
    let out: Vec<u8> = c_bytes_unchecked(s).iter().map(|b| b.to_ascii_uppercase()).collect();
    c_malloc_bytes(&out)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_string_starts_with(
    s: *const c_char,
    prefix: *const c_char,
) -> i64 {
    if s.is_null() || prefix.is_null() {
        return 0;
    }
    if c_bytes_unchecked(s).starts_with(c_bytes_unchecked(prefix)) { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_string_ends_with(
    s: *const c_char,
    suffix: *const c_char,
) -> i64 {
    if s.is_null() || suffix.is_null() {
        return 0;
    }
    if c_bytes_unchecked(s).ends_with(c_bytes_unchecked(suffix)) { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_string_contains(s: *const c_char, sub: *const c_char) -> i64 {
    if s.is_null() || sub.is_null() {
        return 0;
    }
    let hay = c_bytes_unchecked(s);
    let needle = c_bytes_unchecked(sub);
    if needle.is_empty() {
        return 1;
    }
    if hay.windows(needle.len()).any(|w| w == needle) { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_crypto_hash_dummy(_data: *const c_char) -> *mut c_char {
    c_malloc_str("")
}
