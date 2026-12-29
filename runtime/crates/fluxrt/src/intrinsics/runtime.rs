//! RuntimeStdLib implementation (`flux_std_runtime_*`, 10 ABI symbols).

use crate::collections::list::{flux_list_build, flux_list_push};
use crate::core::init::{flux_core_get_argc, flux_core_get_argv};
use crate::ffi_alloc::{c_bytes_unchecked, c_strdup_ptr};
use std::ffi::{c_char, c_void};
use std::io::{self, Write};
use std::ptr;

#[no_mangle]
pub extern "C" fn flux_std_runtime_backend() -> *const c_char {
    b"llvm\0".as_ptr() as *const c_char
}

#[no_mangle]
pub extern "C" fn flux_std_runtime_compiler_version() -> *const c_char {
    b"1.1.0\0".as_ptr() as *const c_char
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_runtime_get_args(
    build: Option<unsafe extern "C" fn(i64, i64) -> *mut c_void>,
    push: Option<unsafe extern "C" fn(*mut c_void, i64, i64, *const c_char) -> *mut c_void>,
) -> *mut c_void {
    let build_fn = build.unwrap_or(flux_list_build);
    let push_fn = push.unwrap_or(flux_list_push);
    let mut lst = build_fn(0, 4);
    let argc = flux_core_get_argc();
    let argv = flux_core_get_argv();
    if argv.is_null() {
        return lst;
    }
    for i in 1..argc {
        let arg = *argv.add(i as usize);
        if !arg.is_null() {
            lst = push_fn(lst, 4, 0, c_strdup_ptr(arg));
        }
    }
    lst
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_runtime_executable_path() -> *const c_char {
    let argc = flux_core_get_argc();
    let argv = flux_core_get_argv();
    if !argv.is_null() && argc > 0 {
        let a0 = *argv;
        if !a0.is_null() {
            return a0;
        }
    }
    b"theflux.exe\0".as_ptr() as *const c_char
}

#[no_mangle]
pub extern "C" fn flux_std_runtime_allocated_memory() -> i64 {
    1_048_576
}

#[no_mangle]
pub extern "C" fn flux_std_runtime_heap_size() -> i64 {
    16_777_216
}

#[no_mangle]
pub extern "C" fn flux_std_runtime_pointer_of(p: *mut c_void) -> i64 {
    p as usize as i64
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_runtime_panic(msg: *const c_char) -> i64 {
    let text = if msg.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(msg)).into_owned()
    };
    let mut err = io::stderr().lock();
    let _ = writeln!(err, "FLUX RUNTIME PANIC: {}", text);
    let _ = err.flush();
    std::process::exit(1);
}

#[no_mangle]
pub extern "C" fn flux_std_runtime_trap() -> i64 {
    std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_runtime_stack_trace(
    build: Option<unsafe extern "C" fn(i64, i64) -> *mut c_void>,
    push: Option<unsafe extern "C" fn(*mut c_void, i64, i64, *const c_char) -> *mut c_void>,
) -> *mut c_void {
    let (Some(b), Some(p)) = (build, push) else {
        return ptr::null_mut();
    };
    let mut l = b(2, 4);
    l = p(l, 4, 0, b"main\0".as_ptr() as *const c_char);
    l = p(l, 4, 1, b"runtimeStackTrace\0".as_ptr() as *const c_char);
    l
}
