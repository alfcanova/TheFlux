//! Core runtime initialization & argc/argv global state.

use std::ffi::{c_char, c_int};
use std::sync::atomic::{AtomicI32, AtomicPtr, Ordering};

static S_ARGC: AtomicI32 = AtomicI32::new(0);
static S_ARGV: AtomicPtr<*mut c_char> = AtomicPtr::new(std::ptr::null_mut());

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_init_args(argc: c_int, argv: *mut *mut c_char) {
    S_ARGC.store(argc, Ordering::Relaxed);
    S_ARGV.store(argv, Ordering::Relaxed);
}

#[no_mangle]
pub unsafe extern "C" fn flux_runtime_init(argc: c_int, argv: *mut *mut c_char) {
    flux_runtime_init_args(argc, argv);
}

#[no_mangle]
pub extern "C" fn flux_runtime_shutdown() {
    // Cleanup any global state if necessary
}

#[no_mangle]
pub extern "C" fn flux_core_get_argc() -> c_int {
    S_ARGC.load(Ordering::Relaxed)
}

#[no_mangle]
pub extern "C" fn flux_core_get_argv() -> *mut *mut c_char {
    S_ARGV.load(Ordering::Relaxed)
}
