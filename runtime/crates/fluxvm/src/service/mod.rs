use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use crate::cache::{fvm_cache_clear, fvm_cache_get_or_load_bytes, fvm_cache_get_or_load_file, fvm_cache_stats};
use crate::engine::execute_module;

#[cfg(windows)]
pub mod windows;
#[cfg(unix)]
pub mod posix;

pub const FLUX_IPC_MAGIC: u32 = 0x494D_5646; // 'FVMI' little-endian
pub const FLUX_IPC_VERSION: u16 = 2;

#[repr(u16)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FluxIpcOp {
    ExecPath = 1,
    ExecBuffer = 2,
    Ping = 3,
    Stats = 4,
    CacheClear = 5,
    Shutdown = 6,
}

impl FluxIpcOp {
    pub fn from_u16(v: u16) -> Option<Self> {
        match v {
            1 => Some(Self::ExecPath),
            2 => Some(Self::ExecBuffer),
            3 => Some(Self::Ping),
            4 => Some(Self::Stats),
            5 => Some(Self::CacheClear),
            6 => Some(Self::Shutdown),
            _ => None,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IpcReqHdr {
    pub magic: u32,
    pub version: u16,
    pub opcode: u16,
    pub flags: u32,
    pub payload_len: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IpcRespHdr {
    pub magic: u32,
    pub exit_code: i32,
    pub flags: u32,
    pub stdout_len: u32,
    pub stderr_len: u32,
    pub reserved: u32,
    pub elapsed_us: u64,
    pub instructions: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct FluxIpcStats {
    pub uptime_sec: u64,
    pub total_requests: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub cached_modules: u32,
    pub active_workers: u32,
    pub pid: u32,
    pub is_system_service: u32,
}

#[allow(dead_code)]
pub struct FluxIpcResponse {
    pub exit_code: i32,
    pub flags: u32,
    pub elapsed_us: u64,
    pub instructions: u64,
    pub stdout_buf: Vec<u8>,
    pub stderr_buf: Vec<u8>,
}

pub static RUNNING: AtomicBool = AtomicBool::new(true);
pub static ACTIVE_WORKERS: AtomicI32 = AtomicI32::new(0);
pub static TOTAL_REQUESTS: AtomicU64 = AtomicU64::new(0);
pub static IS_SYSTEM_SERVICE: AtomicBool = AtomicBool::new(false);
static START_TIME: OnceLock<Instant> = OnceLock::new();
static CWD_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

pub fn init_server_state(is_system: bool) {
    let _ = START_TIME.get_or_init(Instant::now);
    let _ = CWD_LOCK.get_or_init(|| Mutex::new(()));
    IS_SYSTEM_SERVICE.store(is_system, Ordering::Relaxed);
    RUNNING.store(true, Ordering::SeqCst);
}

pub fn build_exec_payload(
    primary: &[u8],
    cwd: &str,
    argv: &[String],
    stdin_text: Option<&str>,
) -> Vec<u8> {
    let st = stdin_text.unwrap_or("").as_bytes();
    let cwd_b = cwd.as_bytes();
    let mut total = 4 + primary.len() + 4 + cwd_b.len() + 4 + st.len() + 4;
    for a in argv {
        total += 4 + a.len();
    }
    let mut buf = Vec::with_capacity(total);
    buf.extend_from_slice(&(primary.len() as u32).to_le_bytes());
    buf.extend_from_slice(primary);
    buf.extend_from_slice(&(cwd_b.len() as u32).to_le_bytes());
    buf.extend_from_slice(cwd_b);
    buf.extend_from_slice(&(st.len() as u32).to_le_bytes());
    buf.extend_from_slice(st);
    buf.extend_from_slice(&(argv.len() as u32).to_le_bytes());
    for a in argv {
        let ab = a.as_bytes();
        buf.extend_from_slice(&(ab.len() as u32).to_le_bytes());
        buf.extend_from_slice(ab);
    }
    buf
}

fn rd_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

pub fn parse_exec_payload(pay: &[u8]) -> Option<(&[u8], String, String, Vec<String>)> {
    let mut pos = 0usize;
    if pos + 4 > pay.len() {
        return None;
    }
    let pr_len = rd_u32(pay, pos) as usize;
    pos += 4;
    if pr_len > pay.len() - pos {
        return None;
    }
    let primary = &pay[pos..pos + pr_len];
    pos += pr_len;

    if pos + 4 > pay.len() {
        return None;
    }
    let cwd_len = rd_u32(pay, pos) as usize;
    pos += 4;
    if cwd_len > pay.len() - pos {
        return None;
    }
    let cwd = String::from_utf8_lossy(&pay[pos..pos + cwd_len]).into_owned();
    pos += cwd_len;

    if pos + 4 > pay.len() {
        return None;
    }
    let st_len = rd_u32(pay, pos) as usize;
    pos += 4;
    if st_len > pay.len() - pos {
        return None;
    }
    let stdin_s = String::from_utf8_lossy(&pay[pos..pos + st_len]).into_owned();
    pos += st_len;

    if pos + 4 > pay.len() {
        return None;
    }
    let argc = rd_u32(pay, pos) as usize;
    pos += 4;
    if argc > 4096 {
        return None;
    }
    let mut argv = Vec::with_capacity(argc);
    for _ in 0..argc {
        if pos + 4 > pay.len() {
            return None;
        }
        let alen = rd_u32(pay, pos) as usize;
        pos += 4;
        if alen > pay.len() - pos {
            return None;
        }
        argv.push(String::from_utf8_lossy(&pay[pos..pos + alen]).into_owned());
        pos += alen;
    }
    Some((primary, cwd, stdin_s, argv))
}

pub fn handle_request(hdr: IpcReqHdr, pay: &[u8]) -> (IpcRespHdr, Vec<u8>, Vec<u8>, bool) {
    let t0 = Instant::now();
    let mut rh = IpcRespHdr {
        magic: FLUX_IPC_MAGIC,
        exit_code: 0,
        flags: 0,
        stdout_len: 0,
        stderr_len: 0,
        reserved: 0,
        elapsed_us: 0,
        instructions: 0,
    };
    let mut out_stdout: Vec<u8> = Vec::new();
    let mut out_stderr: Vec<u8> = Vec::new();
    let mut should_shutdown = false;

    match FluxIpcOp::from_u16(hdr.opcode) {
        Some(FluxIpcOp::Ping) => {
            rh.exit_code = 0;
        }
        Some(FluxIpcOp::Stats) => {
            let (hits, misses, entries) = fvm_cache_stats();
            let uptime_sec = START_TIME.get().map(|t| t.elapsed().as_secs()).unwrap_or(0);
            let st = FluxIpcStats {
                uptime_sec,
                total_requests: TOTAL_REQUESTS.load(Ordering::Relaxed),
                cache_hits: hits,
                cache_misses: misses,
                cached_modules: entries as u32,
                active_workers: ACTIVE_WORKERS.load(Ordering::Relaxed).max(0) as u32,
                pid: std::process::id(),
                is_system_service: if IS_SYSTEM_SERVICE.load(Ordering::Relaxed) { 1 } else { 0 },
            };
            let bytes = unsafe {
                std::slice::from_raw_parts(&st as *const FluxIpcStats as *const u8, std::mem::size_of::<FluxIpcStats>())
            };
            out_stdout.extend_from_slice(bytes);
            rh.exit_code = 0;
        }
        Some(FluxIpcOp::CacheClear) => {
            fvm_cache_clear();
            rh.exit_code = 0;
        }
        Some(FluxIpcOp::Shutdown) => {
            rh.exit_code = 0;
            RUNNING.store(false, Ordering::SeqCst);
            should_shutdown = true;
        }
        Some(FluxIpcOp::ExecPath) | Some(FluxIpcOp::ExecBuffer) => {
            TOTAL_REQUESTS.fetch_add(1, Ordering::Relaxed);
            if let Some((primary, cwd, stdin_s, argv)) = parse_exec_payload(pay) {
                let _cwd_guard = if !cwd.is_empty() {
                    let g = CWD_LOCK.get_or_init(|| Mutex::new(())).lock().ok();
                    let prev = std::env::current_dir().ok();
                    let changed = std::env::set_current_dir(&cwd).is_ok();
                    Some((g, prev, changed))
                } else {
                    None
                };

                let stdin_opt = if stdin_s.is_empty() { None } else { Some(stdin_s.as_str()) };
                let loaded = if hdr.opcode == FluxIpcOp::ExecPath as u16 {
                    let p = String::from_utf8_lossy(primary);
                    fvm_cache_get_or_load_file(&p)
                } else {
                    fvm_cache_get_or_load_bytes(primary)
                };

                match loaded {
                    Ok((mod_ref, cache_hit)) => {
                        let res = execute_module(&mod_ref, stdin_opt, &argv, true);
                        rh.exit_code = res.exit_code;
                        rh.flags = if cache_hit { 1 } else { 0 };
                        rh.instructions = res.instructions;
                        out_stdout = res.stdout_buf;
                        out_stderr = res.stderr_buf;
                    }
                    Err(e) => {
                        rh.exit_code = 1;
                        out_stderr = format!("[FVM] {}\n", e).into_bytes();
                    }
                }

                if let Some((_g, Some(prev), true)) = _cwd_guard {
                    let _ = std::env::set_current_dir(prev);
                }
            } else {
                rh.exit_code = 1;
            }
        }
        None => {
            rh.exit_code = 1;
        }
    }

    rh.elapsed_us = t0.elapsed().as_micros() as u64;
    rh.stdout_len = out_stdout.len() as u32;
    rh.stderr_len = out_stderr.len() as u32;
    (rh, out_stdout, out_stderr, should_shutdown)
}

pub fn get_endpoint(user_mode: bool) -> String {
    #[cfg(windows)]
    {
        let _ = user_mode;
        windows::PIPE_NAME_A.to_string()
    }
    #[cfg(unix)]
    {
        posix::get_endpoint(user_mode)
    }
}

pub fn is_active() -> bool {
    #[cfg(windows)]
    {
        windows::is_active()
    }
    #[cfg(unix)]
    {
        posix::is_active()
    }
}

pub fn ipc_exec_path(
    abs_path: &str,
    cwd: &str,
    argv: &[String],
    stdin_text: Option<&str>,
    timeout_ms: u32,
) -> Result<FluxIpcResponse, i32> {
    let pay = build_exec_payload(abs_path.as_bytes(), cwd, argv, stdin_text);
    ipc_roundtrip(FluxIpcOp::ExecPath as u16, &pay, timeout_ms)
}

pub fn ipc_ping(timeout_ms: u32) -> Result<u64, i32> {
    let t0 = Instant::now();
    ipc_roundtrip(FluxIpcOp::Ping as u16, &[], timeout_ms)?;
    Ok(t0.elapsed().as_micros() as u64)
}

pub fn ipc_stats(timeout_ms: u32) -> Result<FluxIpcStats, i32> {
    let r = ipc_roundtrip(FluxIpcOp::Stats as u16, &[], timeout_ms)?;
    if r.stdout_buf.len() < std::mem::size_of::<FluxIpcStats>() {
        return Err(-4);
    }
    let mut st = FluxIpcStats::default();
    unsafe {
        std::ptr::copy_nonoverlapping(
            r.stdout_buf.as_ptr(),
            &mut st as *mut FluxIpcStats as *mut u8,
            std::mem::size_of::<FluxIpcStats>(),
        );
    }
    Ok(st)
}

pub fn ipc_cache_clear(timeout_ms: u32) -> Result<(), i32> {
    ipc_roundtrip(FluxIpcOp::CacheClear as u16, &[], timeout_ms).map(|_| ())
}

pub fn ipc_shutdown(timeout_ms: u32) -> Result<(), i32> {
    ipc_roundtrip(FluxIpcOp::Shutdown as u16, &[], timeout_ms).map(|_| ())
}

fn ipc_roundtrip(opcode: u16, pay: &[u8], timeout_ms: u32) -> Result<FluxIpcResponse, i32> {
    #[cfg(windows)]
    {
        windows::ipc_roundtrip(opcode, pay, timeout_ms)
    }
    #[cfg(unix)]
    {
        posix::ipc_roundtrip(opcode, pay, timeout_ms)
    }
}

pub fn daemon_run(user_mode: bool) -> i32 {
    #[cfg(windows)]
    {
        let _ = user_mode;
        windows::daemon_run()
    }
    #[cfg(unix)]
    {
        posix::daemon_run(user_mode)
    }
}

pub fn service_action(action: &str, exe_path: &str, user_mode: bool) -> i32 {
    #[cfg(windows)]
    {
        let _ = user_mode;
        windows::service_action(action, exe_path)
    }
    #[cfg(unix)]
    {
        posix::service_action(action, exe_path, user_mode)
    }
}
