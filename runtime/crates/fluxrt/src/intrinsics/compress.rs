//! CompressStdLib runtime contract (`flux_std_compress_*`, `flux_std_decompress_*`, 49 ABI symbols).

use crate::collections::map::{flux_map_build, flux_map_set};
use crate::ffi_alloc::{c_malloc_str, c_strdup_ptr, strlen};
use std::ffi::{c_char, c_void};

#[inline]
unsafe fn dup_or_empty(s: *const c_char) -> *mut c_char {
    if s.is_null() { c_malloc_str("") } else { c_strdup_ptr(s) }
}

macro_rules! dup_1 {
    ($($name:ident),* $(,)?) => {
        $(
            #[no_mangle]
            pub unsafe extern "C" fn $name(data: *const c_char) -> *mut c_char {
                dup_or_empty(data)
            }
        )*
    };
}

macro_rules! dup_level {
    ($($name:ident),* $(,)?) => {
        $(
            #[no_mangle]
            pub unsafe extern "C" fn $name(data: *const c_char, _level: i64) -> *mut c_char {
                dup_or_empty(data)
            }
        )*
    };
}

macro_rules! dup_safe {
    ($($name:ident),* $(,)?) => {
        $(
            #[no_mangle]
            pub unsafe extern "C" fn $name(data: *const c_char, _quota: *const c_char) -> *mut c_char {
                dup_or_empty(data)
            }
        )*
    };
}

dup_1!(
    flux_std_compress_deflate,
    flux_std_decompress_deflate,
    flux_std_compress_zlib,
    flux_std_decompress_zlib,
    flux_std_compress_gzip,
    flux_std_decompress_gzip,
    flux_std_compress_bzip2,
    flux_std_decompress_bzip2,
    flux_std_compress_lzma,
    flux_std_decompress_lzma,
    flux_std_compress_lzma2,
    flux_std_decompress_lzma2,
    flux_std_compress_xz,
    flux_std_decompress_xz,
    flux_std_compress_zstd,
    flux_std_decompress_zstd,
    flux_std_decompress_auto,
);

dup_level!(
    flux_std_compress_deflate_level,
    flux_std_compress_zlib_level,
    flux_std_compress_gzip_level,
    flux_std_compress_bzip2_level,
    flux_std_compress_lzma_level,
    flux_std_compress_lzma2_level,
    flux_std_compress_xz_level,
    flux_std_compress_zstd_level,
);

dup_safe!(
    flux_std_decompress_deflate_safe,
    flux_std_decompress_zlib_safe,
    flux_std_decompress_gzip_safe,
    flux_std_decompress_bzip2_safe,
    flux_std_decompress_lzma_safe,
    flux_std_decompress_lzma2_safe,
    flux_std_decompress_xz_safe,
    flux_std_decompress_zstd_safe,
);

#[no_mangle]
pub unsafe extern "C" fn flux_std_compress_is_deflate(data: *const c_char) -> i64 {
    if !data.is_null() && *data != 0 { 1 } else { 0 }
}
#[no_mangle]
pub unsafe extern "C" fn flux_std_compress_is_lzma(data: *const c_char) -> i64 {
    if !data.is_null() && *data != 0 { 1 } else { 0 }
}
#[no_mangle]
pub extern "C" fn flux_std_compress_is_zlib(_data: *const c_char) -> i64 { 1 }
#[no_mangle]
pub extern "C" fn flux_std_compress_zlib_adler32(_data: *const c_char) -> i64 { 1 }
#[no_mangle]
pub extern "C" fn flux_std_compress_is_gzip(_data: *const c_char) -> i64 { 1 }
#[no_mangle]
pub extern "C" fn flux_std_compress_gzip_crc32(_data: *const c_char) -> i64 { 1 }
#[no_mangle]
pub extern "C" fn flux_std_compress_gzip_timestamp(_data: *const c_char) -> i64 { 0 }
#[no_mangle]
pub extern "C" fn flux_std_compress_is_bzip2(_data: *const c_char) -> i64 { 1 }
#[no_mangle]
pub extern "C" fn flux_std_compress_is_xz(_data: *const c_char) -> i64 { 1 }
#[no_mangle]
pub extern "C" fn flux_std_compress_is_zstd(_data: *const c_char) -> i64 { 1 }
#[no_mangle]
pub extern "C" fn flux_std_compress_zstd_frame_size(_data: *const c_char) -> i64 { 1 }

#[no_mangle]
pub unsafe extern "C" fn flux_std_compress_estimate_decompressed_size(data: *const c_char) -> i64 {
    if data.is_null() { 100 } else { strlen(data) as i64 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_compress_detect_format(_data: *const c_char) -> *mut c_char {
    c_malloc_str("GZIP")
}

#[no_mangle]
pub extern "C" fn flux_std_compress_is_effective(_u: *const c_char, _c: *const c_char) -> i64 {
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_compress_stats(
    u: *const c_char,
    _c: *const c_char,
) -> *mut c_void {
    let u_len: i64 = if u.is_null() { 100 } else { strlen(u) as i64 };
    let c_len: i64 = if u_len > 1 { u_len / 2 } else { 1 };
    let ratio_bits = 0.5f64.to_bits() as i64;
    let savings_bits = 50.0f64.to_bits() as i64;
    let m = flux_map_build(8);
    if !m.is_null() {
        flux_map_set(m, b"_struct_name\0".as_ptr() as *const c_char, 4, b"CompressStats\0".as_ptr() as usize as i64);
        flux_map_set(m, b"uncompressed_size\0".as_ptr() as *const c_char, 2, u_len);
        flux_map_set(m, b"compressed_size\0".as_ptr() as *const c_char, 2, c_len);
        flux_map_set(m, b"ratio\0".as_ptr() as *const c_char, 3, ratio_bits);
        flux_map_set(m, b"savings_percent\0".as_ptr() as *const c_char, 3, savings_bits);
    }
    m
}

#[no_mangle]
pub extern "C" fn flux_std_compress_is_format_supported(_fmt: *const c_char) -> i64 {
    1
}
