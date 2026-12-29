//! OsStdLib runtime implementation (`flux_std_os_*`, 29 ABI symbols).

use crate::collections::list::{flux_list_build, flux_list_push};
use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_str};
use std::env;
use std::ffi::{c_char, c_int, c_void};
use std::process::Command;
use std::thread;
use std::time::Duration;

#[cfg(not(windows))]
extern "C" {
    fn system(command: *const c_char) -> c_int;
}

#[cfg(windows)]
fn win_cmd_wrap(raw: &str) -> String {
    let t = raw.trim();
    if t.starts_with("\"\"") && t.ends_with("\"\"") && t.len() >= 4 {
        t.to_string()
    } else {
        format!("\"{}\"", t)
    }
}

unsafe fn to_str_opt(p: *const c_char) -> Option<String> {
    if p.is_null() || *p == 0 {
        return None;
    }
    Some(String::from_utf8_lossy(c_bytes_unchecked(p)).into_owned())
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_get_env(name: *const c_char) -> *mut c_char {
    let Some(k) = to_str_opt(name) else {
        return c_malloc_str("");
    };
    match env::var(&k) {
        Ok(v) => c_malloc_str(&v),
        Err(_) => c_malloc_str(""),
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_get_env_or_default(
    name: *const c_char,
    def_val: *const c_char,
) -> *mut c_char {
    let def = if def_val.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(def_val)).into_owned()
    };
    let Some(k) = to_str_opt(name) else {
        return c_malloc_str(&def);
    };
    match env::var(&k) {
        Ok(v) => c_malloc_str(&v),
        Err(_) => c_malloc_str(&def),
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_set_env(name: *const c_char, val: *const c_char) -> i64 {
    let Some(k) = to_str_opt(name) else {
        return 0;
    };
    let v = if val.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(val)).into_owned()
    };
    env::set_var(&k, &v);
    #[cfg(windows)]
    {
        extern "C" {
            fn _putenv_s(varname: *const c_char, value_string: *const c_char) -> c_int;
        }
        let val_ptr = if val.is_null() {
            b"\0".as_ptr() as *const c_char
        } else {
            val
        };
        let _ = _putenv_s(name, val_ptr);
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_has_env(name: *const c_char) -> i64 {
    let Some(k) = to_str_opt(name) else {
        return 0;
    };
    if env::var_os(&k).is_some() { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_unset_env(name: *const c_char) -> i64 {
    let Some(k) = to_str_opt(name) else {
        return 0;
    };
    env::remove_var(&k);
    #[cfg(windows)]
    {
        extern "C" {
            fn _putenv_s(varname: *const c_char, value_string: *const c_char) -> c_int;
        }
        let _ = _putenv_s(name, b"\0".as_ptr() as *const c_char);
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_list_env(
    build: unsafe extern "C" fn(i64, i64) -> *mut c_void,
    push: unsafe extern "C" fn(*mut c_void, i64, i64, *const c_char) -> *mut c_void,
) -> *mut c_void {
    let mut list = build(0, 4);
    for (k, _) in env::vars() {
        if !k.is_empty() {
            let key = c_malloc_str(&k);
            list = push(list, 4, 0, key);
        }
    }
    list
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_list_env_simple() -> *mut c_void {
    flux_std_os_list_env(flux_list_build, flux_list_push)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_platform() -> *mut c_char {
    #[cfg(target_os = "windows")]
    return c_malloc_str("windows");
    #[cfg(target_os = "macos")]
    return c_malloc_str("darwin");
    #[cfg(target_os = "linux")]
    return c_malloc_str("linux");
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    return c_malloc_str("unknown");
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_arch() -> *mut c_char {
    #[cfg(target_arch = "x86_64")]
    return c_malloc_str("x86_64");
    #[cfg(target_arch = "aarch64")]
    return c_malloc_str("arm64");
    #[cfg(target_arch = "riscv64")]
    return c_malloc_str("riscv64");
    #[cfg(target_arch = "x86")]
    return c_malloc_str("x86");
    #[cfg(target_arch = "arm")]
    return c_malloc_str("arm");
    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        target_arch = "riscv64",
        target_arch = "x86",
        target_arch = "arm"
    )))]
    return c_malloc_str("unknown");
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_family() -> *mut c_char {
    #[cfg(windows)]
    return c_malloc_str("windows");
    #[cfg(not(windows))]
    return c_malloc_str("posix");
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_hostname() -> *mut c_char {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetComputerNameA(lp_buffer: *mut u8, n_size: *mut u32) -> i32;
        }
        let mut buf = [0u8; 256];
        let mut sz = buf.len() as u32;
        if GetComputerNameA(buf.as_mut_ptr(), &mut sz) != 0 {
            let s = String::from_utf8_lossy(&buf[..sz as usize]).to_ascii_lowercase();
            return c_malloc_str(&s);
        }
        if let Ok(h) = env::var("COMPUTERNAME") {
            return c_malloc_str(&h.to_ascii_lowercase());
        }
        c_malloc_str("localhost")
    }
    #[cfg(not(windows))]
    {
        extern "C" {
            fn gethostname(name: *mut u8, len: usize) -> c_int;
        }
        let mut buf = [0u8; 256];
        if gethostname(buf.as_mut_ptr(), buf.len()) == 0 {
            let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
            let s = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
            return c_malloc_str(&s);
        }
        if let Ok(h) = env::var("HOSTNAME") {
            return c_malloc_str(&h.to_ascii_lowercase());
        }
        c_malloc_str("localhost")
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_line_separator() -> *mut c_char {
    #[cfg(windows)]
    return c_malloc_str("\r\n");
    #[cfg(not(windows))]
    return c_malloc_str("\n");
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_path_separator() -> *mut c_char {
    #[cfg(windows)]
    return c_malloc_str(";");
    #[cfg(not(windows))]
    return c_malloc_str(":");
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_dir_separator() -> *mut c_char {
    #[cfg(windows)]
    return c_malloc_str("\\");
    #[cfg(not(windows))]
    return c_malloc_str("/");
}

#[no_mangle]
pub extern "C" fn flux_std_os_get_pid() -> i64 {
    std::process::id() as i64
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_get_parent_pid() -> i64 {
    #[cfg(windows)]
    {
        const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
        const INVALID_HANDLE_VALUE: isize = -1;

        #[repr(C)]
        struct ProcessEntry32A {
            dw_size: u32,
            cnt_usage: u32,
            th32_process_id: u32,
            th32_default_heap_id: usize,
            th32_module_id: u32,
            cnt_threads: u32,
            th32_parent_process_id: u32,
            pc_pri_class_base: i32,
            dw_flags: u32,
            sz_exe_file: [u8; 260],
        }

        #[link(name = "kernel32")]
        extern "system" {
            fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> isize;
            fn Process32First(h_snapshot: isize, lppe: *mut ProcessEntry32A) -> i32;
            fn Process32Next(h_snapshot: isize, lppe: *mut ProcessEntry32A) -> i32;
            fn CloseHandle(h_object: isize) -> i32;
        }

        let current_pid = std::process::id();
        let mut ppid: u32 = 0;
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap != INVALID_HANDLE_VALUE && snap != 0 {
            let mut pe = std::mem::zeroed::<ProcessEntry32A>();
            pe.dw_size = std::mem::size_of::<ProcessEntry32A>() as u32;
            if Process32First(snap, &mut pe) != 0 {
                loop {
                    if pe.th32_process_id == current_pid {
                        ppid = pe.th32_parent_process_id;
                        break;
                    }
                    if Process32Next(snap, &mut pe) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
        ppid as i64
    }
    #[cfg(not(windows))]
    {
        extern "C" {
            fn getppid() -> i32;
        }
        getppid() as i64
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_cwd() -> *mut c_char {
    match env::current_dir() {
        Ok(p) => c_malloc_str(&p.to_string_lossy().replace('\\', "/")),
        Err(_) => c_malloc_str(""),
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_chdir(path: *const c_char) -> i64 {
    let Some(p) = to_str_opt(path) else {
        return 0;
    };
    if env::set_current_dir(&p).is_ok() { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_exec(cmd: *const c_char) -> i64 {
    if cmd.is_null() {
        return -1;
    }
    #[cfg(windows)]
    {
        let Some(c) = to_str_opt(cmd) else {
            return 0;
        };
        if c.trim().is_empty() {
            return 0;
        }
        use std::os::windows::process::CommandExt;
        let wrapped = win_cmd_wrap(&c);
        match Command::new("cmd.exe")
            .raw_arg("/S")
            .raw_arg("/C")
            .raw_arg(&wrapped)
            .status()
        {
            Ok(st) => st.code().unwrap_or(-1) as i64,
            Err(_) => -1,
        }
    }
    #[cfg(not(windows))]
    {
        let rc = system(cmd);
        if rc == -1 {
            -1
        } else {
            ((rc >> 8) & 0xFF) as i64
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_exec_output(cmd: *const c_char) -> *mut c_char {
    let Some(c) = to_str_opt(cmd) else {
        return c_malloc_str("");
    };
    if c.trim().is_empty() {
        return c_malloc_str("");
    }
    let output = {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let wrapped = win_cmd_wrap(&c);
            Command::new("cmd.exe")
                .raw_arg("/S")
                .raw_arg("/C")
                .raw_arg(&wrapped)
                .output()
        }
        #[cfg(not(windows))]
        {
            Command::new("/bin/sh").arg("-c").arg(&c).output()
        }
    };
    match output {
        Ok(o) => {
            let s = String::from_utf8_lossy(&o.stdout);
            let trimmed = s.trim_end_matches(['\r', '\n', ' ', '\t']);
            c_malloc_str(trimmed)
        }
        Err(_) => c_malloc_str(""),
    }
}

#[no_mangle]
pub extern "C" fn flux_std_os_exit(code: i64) -> i64 {
    std::process::exit(code as i32)
}

#[no_mangle]
pub extern "C" fn flux_std_os_sleep(ms: i64) -> i64 {
    if ms > 0 {
        thread::sleep(Duration::from_millis(ms as u64));
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_user_name() -> *mut c_char {
    #[cfg(windows)]
    {
        c_malloc_str(&env::var("USERNAME").unwrap_or_default())
    }
    #[cfg(not(windows))]
    {
        let u = env::var("USER")
            .or_else(|_| env::var("LOGNAME"))
            .unwrap_or_default();
        c_malloc_str(&u)
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_home_dir() -> *mut c_char {
    let raw = {
        #[cfg(windows)]
        {
            env::var("USERPROFILE").unwrap_or_else(|_| {
                match (env::var("HOMEDRIVE"), env::var("HOMEPATH")) {
                    (Ok(hd), Ok(hp)) => format!("{}{}", hd, hp),
                    _ => String::new(),
                }
            })
        }
        #[cfg(not(windows))]
        {
            env::var("HOME").unwrap_or_default()
        }
    };
    c_malloc_str(&raw.replace('\\', "/"))
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_temp_dir() -> *mut c_char {
    let mut s = env::temp_dir().to_string_lossy().replace('\\', "/");
    while s.len() > 1 && s.ends_with('/') {
        s.pop();
    }
    c_malloc_str(&s)
}

#[no_mangle]
pub extern "C" fn flux_std_os_cpu_count() -> i64 {
    thread::available_parallelism()
        .map(|n| n.get() as i64)
        .unwrap_or(1)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_uptime() -> i64 {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetTickCount64() -> u64;
        }
        (GetTickCount64() / 1000) as i64
    }
    #[cfg(target_os = "linux")]
    {
        #[repr(C)]
        struct Timespec {
            tv_sec: i64,
            tv_nsec: i64,
        }
        extern "C" {
            fn clock_gettime(clk_id: c_int, tp: *mut Timespec) -> c_int;
        }
        let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
        // CLOCK_BOOTTIME = 7 on Linux
        if clock_gettime(7, &mut ts) == 0 {
            ts.tv_sec
        } else {
            0
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        0
    }
}

#[cfg(windows)]
#[repr(C)]
pub(crate) struct MemoryStatusEx {
    pub dw_length: u32,
    pub dw_memory_load: u32,
    pub ull_total_phys: u64,
    pub ull_avail_phys: u64,
    pub ull_total_page_file: u64,
    pub ull_avail_page_file: u64,
    pub ull_total_virtual: u64,
    pub ull_avail_virtual: u64,
    pub ull_avail_extended_virtual: u64,
}

#[cfg(windows)]
pub(crate) unsafe fn win_memory_status() -> Option<MemoryStatusEx> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
    }
    let mut ms = std::mem::zeroed::<MemoryStatusEx>();
    ms.dw_length = std::mem::size_of::<MemoryStatusEx>() as u32;
    if GlobalMemoryStatusEx(&mut ms) != 0 {
        Some(ms)
    } else {
        None
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_memory_total() -> i64 {
    #[cfg(windows)]
    {
        win_memory_status()
            .map(|m| m.ull_total_phys as i64)
            .unwrap_or(0)
    }
    #[cfg(target_os = "linux")]
    {
        extern "C" {
            fn sysconf(name: c_int) -> std::ffi::c_long;
        }
        // _SC_PHYS_PAGES = 85, _SC_PAGESIZE = 30 on Linux
        let pages = sysconf(85);
        let ps = sysconf(30);
        if pages > 0 && ps > 0 {
            (pages as i64) * (ps as i64)
        } else {
            0
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_os_memory_free() -> i64 {
    #[cfg(windows)]
    {
        win_memory_status()
            .map(|m| m.ull_avail_phys as i64)
            .unwrap_or(0)
    }
    #[cfg(target_os = "linux")]
    {
        extern "C" {
            fn sysconf(name: c_int) -> std::ffi::c_long;
        }
        // _SC_AVPHYS_PAGES = 86, _SC_PAGESIZE = 30 on Linux
        let pages = sysconf(86);
        let ps = sysconf(30);
        if pages > 0 && ps > 0 {
            (pages as i64) * (ps as i64)
        } else {
            0
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        0
    }
}
