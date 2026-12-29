//! Directory & Path operations (`flux_std_io_*`, 9 ABI symbols).

use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_str};
use std::ffi::{c_char, c_void};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

unsafe fn path_str(p: *const c_char) -> Option<String> {
    if p.is_null() || *p == 0 {
        return None;
    }
    Some(String::from_utf8_lossy(c_bytes_unchecked(p)).into_owned())
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_dir_exists(path: *const c_char) -> i64 {
    match path_str(path) {
        Some(p) => match fs::metadata(&p) {
            Ok(m) if m.is_dir() => 1,
            _ => 0,
        },
        None => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_create_dir(path: *const c_char) -> i64 {
    match path_str(path) {
        Some(p) => {
            if Path::new(&p).is_dir() {
                return 1;
            }
            if fs::create_dir(&p).is_ok() { 1 } else { 0 }
        }
        None => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_remove_dir(path: *const c_char) -> i64 {
    match path_str(path) {
        Some(p) => if fs::remove_dir(&p).is_ok() { 1 } else { 0 },
        None => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_path_base_name(path: *const c_char) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return c_malloc_str("");
    };
    let mut norm = p.replace('\\', "/");
    while norm.len() > 1 && norm.ends_with('/') {
        norm.pop();
    }
    let res = match norm.rfind('/') {
        Some(idx) => &norm[idx + 1..],
        None => norm.as_str(),
    };
    c_malloc_str(res)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_path_dir_name(path: *const c_char) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return c_malloc_str("");
    };
    let mut norm = p.replace('\\', "/");
    while norm.len() > 1 && norm.ends_with('/') {
        norm.pop();
    }
    let res = match norm.rfind('/') {
        Some(0) => "/",
        Some(idx) => &norm[..idx],
        None => "",
    };
    c_malloc_str(res)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_path_extension(path: *const c_char) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return c_malloc_str("");
    };
    let mut norm = p.replace('\\', "/");
    while norm.len() > 1 && norm.ends_with('/') {
        norm.pop();
    }
    let base = match norm.rfind('/') {
        Some(idx) => &norm[idx + 1..],
        None => norm.as_str(),
    };
    let ext = match base.rfind('.') {
        Some(idx) => &base[idx + 1..],
        None => "",
    };
    c_malloc_str(ext)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_path_join(
    dir: *const c_char,
    file: *const c_char,
) -> *mut c_char {
    let d_opt = path_str(dir);
    let f_opt = path_str(file);
    let Some(d_raw) = d_opt else {
        return c_malloc_str(f_opt.as_deref().unwrap_or(""));
    };
    let Some(f_raw) = f_opt else {
        return c_malloc_str(&d_raw);
    };
    let mut d = d_raw.replace('\\', "/");
    while d.ends_with('/') {
        d.pop();
    }
    let f = f_raw.trim_start_matches(['/', '\\']);
    c_malloc_str(&format!("{}/{}", d, f))
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_print_err(text: *const c_char) {
    let bytes = if text.is_null() {
        &[][..]
    } else {
        c_bytes_unchecked(text)
    };
    let mut err = io::stderr().lock();
    let _ = err.write_all(bytes);
    let _ = err.write_all(b"\n");
    let _ = err.flush();
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_list_dir(
    path: *const c_char,
    build: unsafe extern "C" fn(i64, i64) -> *mut c_void,
    push: unsafe extern "C" fn(*mut c_void, i64, i64, *const c_char) -> *mut c_void,
) -> *mut c_void {
    let mut list = build(0, 4);
    let Some(p) = path_str(path) else {
        return list;
    };
    if let Ok(entries) = fs::read_dir(&p) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name != "." && name != ".." {
                let copy = c_malloc_str(&name);
                list = push(list, 4, 0, copy);
            }
        }
    }
    list
}
