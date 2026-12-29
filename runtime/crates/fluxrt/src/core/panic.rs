//! Panic & fatal error reporting (never unwinds across C FFI).

use std::ffi::{c_char, c_int, CStr};
use std::io::{self, Write};

pub fn panic_str(msg: &str) -> ! {
    let mut err = io::stderr().lock();
    let _ = writeln!(err, "\n💥 [Flux Panic]: {}", msg);
    let _ = err.flush();
    std::process::exit(1);
}

#[no_mangle]
pub unsafe extern "C" fn flux_panic(message: *const c_char) -> ! {
    let msg = if message.is_null() {
        "Fatal unhandled exception"
    } else {
        CStr::from_ptr(message)
            .to_str()
            .unwrap_or("Fatal unhandled exception")
    };
    panic_str(msg)
}

#[no_mangle]
pub unsafe extern "C" fn flux_report_error(
    error_code: c_int,
    msg: *const c_char,
    file: *const c_char,
    line: c_int,
) {
    let f = if file.is_null() {
        "?"
    } else {
        CStr::from_ptr(file).to_str().unwrap_or("?")
    };
    let m = if msg.is_null() {
        ""
    } else {
        CStr::from_ptr(msg).to_str().unwrap_or("")
    };
    let mut err = io::stderr().lock();
    let _ = writeln!(err, "\n❌ [Flux Error {}] at {}:{}: {}", error_code, f, line, m);
    let _ = err.flush();
}
