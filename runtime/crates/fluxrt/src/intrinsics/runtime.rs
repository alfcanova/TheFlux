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
    b"1.2.0\0".as_ptr() as *const c_char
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

#[cfg(windows)]
fn os_process_mem_bytes() -> (i64, i64) {
    #[repr(C)]
    struct ProcessMemoryCountersEx {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
        private_usage: usize,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn K32GetProcessMemoryInfo(
            process: *mut c_void,
            ppsmem_counters: *mut ProcessMemoryCountersEx,
            cb: u32,
        ) -> i32;
    }
    unsafe {
        let mut pmc = std::mem::zeroed::<ProcessMemoryCountersEx>();
        let sz = std::mem::size_of::<ProcessMemoryCountersEx>() as u32;
        pmc.cb = sz;
        if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, sz) != 0 {
            let alloc = if pmc.private_usage > 0 {
                pmc.private_usage
            } else {
                pmc.pagefile_usage
            };
            let heap = if pmc.working_set_size > 0 {
                pmc.working_set_size
            } else {
                alloc
            };
            return (alloc as i64, heap as i64);
        }
    }
    (0, 0)
}

#[cfg(not(windows))]
fn parse_proc_status_kb(txt: &str, field: &str) -> Option<i64> {
    for line in txt.lines() {
        if let Some(rest) = line.strip_prefix(field) {
            let num_str = rest.split_whitespace().next()?;
            if let Ok(kb) = num_str.parse::<i64>() {
                return Some(kb * 1024);
            }
        }
    }
    None
}

#[cfg(not(windows))]
fn os_process_mem_bytes() -> (i64, i64) {
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        let rss = parse_proc_status_kb(&status, "VmRSS:").unwrap_or(0);
        let data = parse_proc_status_kb(&status, "VmData:").unwrap_or(rss);
        let vsize = parse_proc_status_kb(&status, "VmSize:").unwrap_or(rss);
        if rss > 0 || data > 0 {
            let alloc = if data > 0 { data } else { rss };
            let heap = if rss > 0 { rss } else { vsize };
            return (alloc, heap);
        }
    }
    if let Ok(statm) = std::fs::read_to_string("/proc/self/statm") {
        let mut parts = statm.split_whitespace();
        let vm_pages = parts.next().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
        let rss_pages = parts.next().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
        return (rss_pages * 4096, vm_pages.max(rss_pages) * 4096);
    }
    (0, 0)
}

#[no_mangle]
pub extern "C" fn flux_std_runtime_allocated_memory() -> i64 {
    os_process_mem_bytes().0
}

#[no_mangle]
pub extern "C" fn flux_std_runtime_heap_size() -> i64 {
    os_process_mem_bytes().1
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
