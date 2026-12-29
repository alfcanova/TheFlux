#![cfg(windows)]
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};

use crate::cache::{fvm_cache_init};
use crate::service::{
    handle_request, init_server_state, ACTIVE_WORKERS, FLUX_IPC_MAGIC, FLUX_IPC_VERSION,
    FluxIpcResponse, IpcReqHdr, IpcRespHdr, RUNNING,
};

pub const PIPE_NAME_A: &str = "\\\\.\\pipe\\theflux_fvm";

const INVALID_HANDLE_VALUE: *mut c_void = -1isize as *mut c_void;
const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const OPEN_EXISTING: u32 = 3;
const PIPE_ACCESS_DUPLEX: u32 = 0x0000_0003;
const PIPE_TYPE_BYTE: u32 = 0x0000_0000;
const PIPE_READMODE_BYTE: u32 = 0x0000_0000;
const PIPE_WAIT: u32 = 0x0000_0000;
const PIPE_UNLIMITED_INSTANCES: u32 = 255;
const ERROR_PIPE_CONNECTED: u32 = 535;
const ERROR_SERVICE_EXISTS: u32 = 1073;

const SC_MANAGER_ALL_ACCESS: u32 = 0x000F_003F;
const SC_MANAGER_CONNECT: u32 = 0x0001;
const SERVICE_ALL_ACCESS: u32 = 0x000F_01FF;
const SERVICE_QUERY_STATUS: u32 = 0x0004;
const SERVICE_START: u32 = 0x0010;
const SERVICE_STOP: u32 = 0x0020;
const SERVICE_WIN32_OWN_PROCESS: u32 = 0x0000_0010;
const SERVICE_AUTO_START: u32 = 0x0000_0002;
const SERVICE_ERROR_NORMAL: u32 = 0x0000_0001;
const SERVICE_CONTROL_STOP: u32 = 0x0000_0001;
const SERVICE_CONTROL_SHUTDOWN: u32 = 0x0000_0005;
const SERVICE_STOPPED: u32 = 0x0000_0001;
const SERVICE_START_PENDING: u32 = 0x0000_0002;
const SERVICE_STOP_PENDING: u32 = 0x0000_0003;
const SERVICE_RUNNING: u32 = 0x0000_0004;
const SERVICE_ACCEPT_STOP: u32 = 0x0000_0001;
const SERVICE_ACCEPT_SHUTDOWN: u32 = 0x0000_0004;
const SERVICE_CONFIG_DESCRIPTION: u32 = 1;

const CTRL_C_EVENT: u32 = 0;
const CTRL_BREAK_EVENT: u32 = 1;
const CTRL_CLOSE_EVENT: u32 = 2;

#[repr(C)]
struct SERVICE_STATUS {
    dwServiceType: u32,
    dwCurrentState: u32,
    dwControlsAccepted: u32,
    dwWin32ExitCode: u32,
    dwServiceSpecificExitCode: u32,
    dwCheckPoint: u32,
    dwWaitHint: u32,
}

#[repr(C)]
struct SERVICE_TABLE_ENTRYW {
    lpServiceName: *const u16,
    lpServiceProc: Option<unsafe extern "system" fn(u32, *mut *mut u16)>,
}

#[repr(C)]
struct SERVICE_DESCRIPTIONW {
    lpDescription: *const u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateNamedPipeW(
        lpName: *const u16,
        dwOpenMode: u32,
        dwPipeMode: u32,
        nMaxInstances: u32,
        nOutBufferSize: u32,
        nInBufferSize: u32,
        nDefaultTimeOut: u32,
        lpSecurityAttributes: *mut c_void,
    ) -> *mut c_void;
    fn ConnectNamedPipe(hNamedPipe: *mut c_void, lpOverlapped: *mut c_void) -> i32;
    fn DisconnectNamedPipe(hNamedPipe: *mut c_void) -> i32;
    fn WaitNamedPipeW(lpNamedPipeName: *const u16, nTimeOut: u32) -> i32;
    fn CreateFileW(
        lpFileName: *const u16,
        dwDesiredAccess: u32,
        dwShareMode: u32,
        lpSecurityAttributes: *mut c_void,
        dwCreationDisposition: u32,
        dwFlagsAndAttributes: u32,
        hTemplateFile: *mut c_void,
    ) -> *mut c_void;
    fn ReadFile(
        hFile: *mut c_void,
        lpBuffer: *mut c_void,
        nNumberOfBytesToRead: u32,
        lpNumberOfBytesRead: *mut u32,
        lpOverlapped: *mut c_void,
    ) -> i32;
    fn WriteFile(
        hFile: *mut c_void,
        lpBuffer: *const c_void,
        nNumberOfBytesToWrite: u32,
        lpNumberOfBytesWritten: *mut u32,
        lpOverlapped: *mut c_void,
    ) -> i32;
    fn FlushFileBuffers(hFile: *mut c_void) -> i32;
    fn CloseHandle(hObject: *mut c_void) -> i32;
    fn GetLastError() -> u32;
    fn Sleep(dwMilliseconds: u32);
    fn SetConsoleCtrlHandler(HandlerRoutine: Option<unsafe extern "system" fn(u32) -> i32>, Add: i32) -> i32;
    fn CreateEventW(lpEventAttributes: *mut c_void, bManualReset: i32, bInitialState: i32, lpName: *const u16) -> *mut c_void;
    fn SetEvent(hEvent: *mut c_void) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenSCManagerW(lpMachineName: *const u16, lpDatabaseName: *const u16, dwDesiredAccess: u32) -> *mut c_void;
    fn CreateServiceW(
        hSCManager: *mut c_void,
        lpServiceName: *const u16,
        lpDisplayName: *const u16,
        dwDesiredAccess: u32,
        dwServiceType: u32,
        dwStartType: u32,
        dwErrorControl: u32,
        lpBinaryPathName: *const u16,
        lpLoadOrderGroup: *const u16,
        lpdwTagId: *mut u32,
        lpDependencies: *const u16,
        lpServiceStartName: *const u16,
        lpPassword: *const u16,
    ) -> *mut c_void;
    fn OpenServiceW(hSCManager: *mut c_void, lpServiceName: *const u16, dwDesiredAccess: u32) -> *mut c_void;
    fn ChangeServiceConfig2W(hService: *mut c_void, dwInfoLevel: u32, lpInfo: *const c_void) -> i32;
    fn StartServiceW(hService: *mut c_void, dwNumServiceArgs: u32, lpServiceArgVectors: *const *const u16) -> i32;
    fn ControlService(hService: *mut c_void, dwControl: u32, lpServiceStatus: *mut SERVICE_STATUS) -> i32;
    fn DeleteService(hService: *mut c_void) -> i32;
    fn QueryServiceStatus(hService: *mut c_void, lpServiceStatus: *mut SERVICE_STATUS) -> i32;
    fn CloseServiceHandle(hSCObject: *mut c_void) -> i32;
    fn StartServiceCtrlDispatcherW(lpServiceStartTable: *const SERVICE_TABLE_ENTRYW) -> i32;
    fn RegisterServiceCtrlHandlerW(
        lpServiceName: *const u16,
        lpHandlerProc: Option<unsafe extern "system" fn(u32)>,
    ) -> *mut c_void;
    fn SetServiceStatus(hServiceStatus: *mut c_void, lpServiceStatus: *mut SERVICE_STATUS) -> i32;
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn write_all_pipe(h: *mut c_void, mut buf: &[u8]) -> bool {
    while !buf.is_empty() {
        let chunk = buf.len().min(65536) as u32;
        let mut wr: u32 = 0;
        let ok = unsafe { WriteFile(h, buf.as_ptr() as *const c_void, chunk, &mut wr, ptr::null_mut()) };
        if ok == 0 || wr == 0 {
            return false;
        }
        buf = &buf[wr as usize..];
    }
    true
}

fn read_all_pipe(h: *mut c_void, mut buf: &mut [u8]) -> bool {
    while !buf.is_empty() {
        let chunk = buf.len().min(65536) as u32;
        let mut rd: u32 = 0;
        let ok = unsafe { ReadFile(h, buf.as_mut_ptr() as *mut c_void, chunk, &mut rd, ptr::null_mut()) };
        if ok == 0 || rd == 0 {
            return false;
        }
        buf = &mut buf[rd as usize..];
    }
    true
}

fn wake_pipe_listener() {
    let wname = to_wide(PIPE_NAME_A);
    unsafe {
        let h = CreateFileW(
            wname.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            ptr::null_mut(),
            OPEN_EXISTING,
            0,
            ptr::null_mut(),
        );
        if h != INVALID_HANDLE_VALUE {
            CloseHandle(h);
        }
    }
}

static STOP_EVENT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static STATUS_HANDLE: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

fn handle_client(pipe_raw: usize) {
    let pipe = pipe_raw as *mut c_void;
    ACTIVE_WORKERS.fetch_add(1, Ordering::Relaxed);

    let mut hdr = IpcReqHdr {
        magic: 0,
        version: 0,
        opcode: 0,
        flags: 0,
        payload_len: 0,
    };
    let hdr_bytes = unsafe {
        std::slice::from_raw_parts_mut(&mut hdr as *mut IpcReqHdr as *mut u8, std::mem::size_of::<IpcReqHdr>())
    };

    let mut shutdown = false;
    if read_all_pipe(pipe, hdr_bytes)
        && hdr.magic == FLUX_IPC_MAGIC
        && hdr.version == FLUX_IPC_VERSION
        && hdr.payload_len <= 64 * 1024 * 1024
    {
        let mut pay = vec![0u8; hdr.payload_len as usize];
        if hdr.payload_len == 0 || read_all_pipe(pipe, &mut pay) {
            let (rh, out_stdout, out_stderr, do_stop) = handle_request(hdr, &pay);
            shutdown = do_stop;
            let rh_bytes = unsafe {
                std::slice::from_raw_parts(&rh as *const IpcRespHdr as *const u8, std::mem::size_of::<IpcRespHdr>())
            };
            let _ = write_all_pipe(pipe, rh_bytes);
            if !out_stdout.is_empty() {
                let _ = write_all_pipe(pipe, &out_stdout);
            }
            if !out_stderr.is_empty() {
                let _ = write_all_pipe(pipe, &out_stderr);
            }
            unsafe {
                FlushFileBuffers(pipe);
            }
        }
    }

    unsafe {
        DisconnectNamedPipe(pipe);
        CloseHandle(pipe);
    }
    ACTIVE_WORKERS.fetch_sub(1, Ordering::Relaxed);

    if shutdown {
        let ev = STOP_EVENT.load(Ordering::Relaxed);
        if !ev.is_null() {
            unsafe { SetEvent(ev) };
        }
        wake_pipe_listener();
    }
}

fn pipe_server_loop() {
    fvm_cache_init(64);
    let wname = to_wide(PIPE_NAME_A);

    while RUNNING.load(Ordering::SeqCst) {
        let pipe = unsafe {
            CreateNamedPipeW(
                wname.as_ptr(),
                PIPE_ACCESS_DUPLEX,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                PIPE_UNLIMITED_INSTANCES,
                65536,
                65536,
                5000,
                ptr::null_mut(),
            )
        };
        if pipe == INVALID_HANDLE_VALUE {
            unsafe { Sleep(50) };
            continue;
        }
        let ok = unsafe {
            ConnectNamedPipe(pipe, ptr::null_mut()) != 0 || GetLastError() == ERROR_PIPE_CONNECTED
        };
        if ok && RUNNING.load(Ordering::SeqCst) {
            let p_raw = pipe as usize;
            if std::thread::Builder::new().spawn(move || handle_client(p_raw)).is_err() {
                handle_client(p_raw);
            }
        } else {
            unsafe { CloseHandle(pipe) };
        }
    }
}

unsafe extern "system" fn console_ctrl_handler(ev: u32) -> i32 {
    if ev == CTRL_C_EVENT || ev == CTRL_BREAK_EVENT || ev == CTRL_CLOSE_EVENT {
        RUNNING.store(false, Ordering::SeqCst);
        wake_pipe_listener();
        1
    } else {
        0
    }
}

pub fn daemon_run() -> i32 {
    init_server_state(false);
    unsafe {
        SetConsoleCtrlHandler(Some(console_ctrl_handler), 1);
    }
    println!("[+] TheFlux FVM v2 Daemon ativo em {} (PID {})", PIPE_NAME_A, std::process::id());
    println!("[*] Pressione Ctrl+C ou execute 'fluxvm --stop' para encerrar.");
    pipe_server_loop();
    0
}

pub fn is_active() -> bool {
    let wname = to_wide(PIPE_NAME_A);
    unsafe { WaitNamedPipeW(wname.as_ptr(), 150) != 0 }
}

pub fn ipc_roundtrip(opcode: u16, pay: &[u8], timeout_ms: u32) -> Result<FluxIpcResponse, i32> {
    let wname = to_wide(PIPE_NAME_A);
    let to = if timeout_ms > 0 { timeout_ms } else { 1000 };
    if unsafe { WaitNamedPipeW(wname.as_ptr(), to) } == 0 {
        return Err(-2);
    }
    let pipe = unsafe {
        CreateFileW(
            wname.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            ptr::null_mut(),
            OPEN_EXISTING,
            0,
            ptr::null_mut(),
        )
    };
    if pipe == INVALID_HANDLE_VALUE {
        return Err(-2);
    }

    let hdr = IpcReqHdr {
        magic: FLUX_IPC_MAGIC,
        version: FLUX_IPC_VERSION,
        opcode,
        flags: 0,
        payload_len: pay.len() as u32,
    };
    let hdr_bytes = unsafe {
        std::slice::from_raw_parts(&hdr as *const IpcReqHdr as *const u8, std::mem::size_of::<IpcReqHdr>())
    };
    if !write_all_pipe(pipe, hdr_bytes) || (!pay.is_empty() && !write_all_pipe(pipe, pay)) {
        unsafe { CloseHandle(pipe) };
        return Err(-3);
    }
    unsafe { FlushFileBuffers(pipe) };

    let mut rh = IpcRespHdr {
        magic: 0,
        exit_code: 0,
        flags: 0,
        stdout_len: 0,
        stderr_len: 0,
        reserved: 0,
        elapsed_us: 0,
        instructions: 0,
    };
    let rh_bytes = unsafe {
        std::slice::from_raw_parts_mut(&mut rh as *mut IpcRespHdr as *mut u8, std::mem::size_of::<IpcRespHdr>())
    };
    if !read_all_pipe(pipe, rh_bytes) || rh.magic != FLUX_IPC_MAGIC {
        unsafe { CloseHandle(pipe) };
        return Err(-4);
    }

    let mut sout = vec![0u8; rh.stdout_len as usize];
    if !sout.is_empty() && !read_all_pipe(pipe, &mut sout) {
        unsafe { CloseHandle(pipe) };
        return Err(-4);
    }
    let mut serr = vec![0u8; rh.stderr_len as usize];
    if !serr.is_empty() && !read_all_pipe(pipe, &mut serr) {
        unsafe { CloseHandle(pipe) };
        return Err(-4);
    }
    unsafe { CloseHandle(pipe) };

    Ok(FluxIpcResponse {
        exit_code: rh.exit_code,
        flags: rh.flags,
        elapsed_us: rh.elapsed_us,
        instructions: rh.instructions,
        stdout_buf: sout,
        stderr_buf: serr,
    })
}

fn report_service_status(state: u32, exit_code: u32, wait_hint: u32) {
    let sh = STATUS_HANDLE.load(Ordering::Relaxed);
    if sh.is_null() {
        return;
    }
    let mut st = SERVICE_STATUS {
        dwServiceType: SERVICE_WIN32_OWN_PROCESS,
        dwCurrentState: state,
        dwControlsAccepted: if state == SERVICE_START_PENDING {
            0
        } else {
            SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_SHUTDOWN
        },
        dwWin32ExitCode: exit_code,
        dwServiceSpecificExitCode: 0,
        dwCheckPoint: 0,
        dwWaitHint: wait_hint,
    };
    unsafe { SetServiceStatus(sh, &mut st) };
}

unsafe extern "system" fn service_ctrl_handler(ctrl: u32) {
    if ctrl == SERVICE_CONTROL_STOP || ctrl == SERVICE_CONTROL_SHUTDOWN {
        report_service_status(SERVICE_STOP_PENDING, 0, 2000);
        RUNNING.store(false, Ordering::SeqCst);
        let ev = STOP_EVENT.load(Ordering::Relaxed);
        if !ev.is_null() {
            SetEvent(ev);
        }
        wake_pipe_listener();
    }
}

unsafe extern "system" fn service_main(_argc: u32, _argv: *mut *mut u16) {
    let sname = to_wide("TheFluxFvmService");
    let sh = RegisterServiceCtrlHandlerW(sname.as_ptr(), Some(service_ctrl_handler));
    if sh.is_null() {
        return;
    }
    STATUS_HANDLE.store(sh, Ordering::Relaxed);
    let ev = CreateEventW(ptr::null_mut(), 1, 0, ptr::null());
    STOP_EVENT.store(ev, Ordering::Relaxed);

    report_service_status(SERVICE_START_PENDING, 0, 3000);
    init_server_state(true);
    report_service_status(SERVICE_RUNNING, 0, 0);
    pipe_server_loop();
    report_service_status(SERVICE_STOPPED, 0, 0);
    if !ev.is_null() {
        CloseHandle(ev);
    }
}

pub fn service_action(action: &str, exe_path: &str) -> i32 {
    let sname = to_wide("TheFluxFvmService");
    let dname = to_wide("TheFlux Virtual Machine v2 Service");
    match action {
        "install" => unsafe {
            let scm = OpenSCManagerW(ptr::null(), ptr::null(), SC_MANAGER_ALL_ACCESS);
            if scm.is_null() {
                eprintln!("[-] Erro ao abrir Windows SCM (execute como Administrador): {}", GetLastError());
                return 1;
            }
            let cmd = to_wide(&format!("\"{}\" --service run", exe_path));
            let svc = CreateServiceW(
                scm, sname.as_ptr(), dname.as_ptr(), SERVICE_ALL_ACCESS,
                SERVICE_WIN32_OWN_PROCESS, SERVICE_AUTO_START, SERVICE_ERROR_NORMAL,
                cmd.as_ptr(), ptr::null(), ptr::null_mut(), ptr::null(), ptr::null(), ptr::null(),
            );
            if svc.is_null() {
                let err = GetLastError();
                CloseServiceHandle(scm);
                if err == ERROR_SERVICE_EXISTS {
                    println!("[*] Servico 'TheFluxFvmService' ja esta instalado.");
                    return 0;
                }
                eprintln!("[-] Falha ao criar servico: {}", err);
                return 1;
            }
            let desc_w = to_wide("TheFlux FVM v2 Resident Bytecode Execution Service");
            let desc = SERVICE_DESCRIPTIONW { lpDescription: desc_w.as_ptr() };
            ChangeServiceConfig2W(svc, SERVICE_CONFIG_DESCRIPTION, &desc as *const _ as *const c_void);
            CloseServiceHandle(svc);
            CloseServiceHandle(scm);
            println!("[+] Servico 'TheFluxFvmService' instalado com sucesso.");
            0
        },
        "uninstall" => unsafe {
            let scm = OpenSCManagerW(ptr::null(), ptr::null(), SC_MANAGER_ALL_ACCESS);
            if scm.is_null() { return 1; }
            let svc = OpenServiceW(scm, sname.as_ptr(), SERVICE_ALL_ACCESS);
            if svc.is_null() {
                CloseServiceHandle(scm);
                return 1;
            }
            let mut st: SERVICE_STATUS = std::mem::zeroed();
            ControlService(svc, SERVICE_CONTROL_STOP, &mut st);
            let ok = DeleteService(svc);
            CloseServiceHandle(svc);
            CloseServiceHandle(scm);
            if ok != 0 { println!("[+] Servico removido."); 0 } else { 1 }
        },
        "start" => unsafe {
            let scm = OpenSCManagerW(ptr::null(), ptr::null(), SC_MANAGER_CONNECT);
            if scm.is_null() { return 1; }
            let svc = OpenServiceW(scm, sname.as_ptr(), SERVICE_START);
            if svc.is_null() { CloseServiceHandle(scm); return 1; }
            let ok = StartServiceW(svc, 0, ptr::null());
            CloseServiceHandle(svc);
            CloseServiceHandle(scm);
            if ok != 0 { println!("[+] Servico iniciado."); 0 } else { 1 }
        },
        "stop" => unsafe {
            let scm = OpenSCManagerW(ptr::null(), ptr::null(), SC_MANAGER_CONNECT);
            if scm.is_null() { return 1; }
            let svc = OpenServiceW(scm, sname.as_ptr(), SERVICE_STOP);
            if svc.is_null() { CloseServiceHandle(scm); return 1; }
            let mut st: SERVICE_STATUS = std::mem::zeroed();
            let ok = ControlService(svc, SERVICE_CONTROL_STOP, &mut st);
            CloseServiceHandle(svc);
            CloseServiceHandle(scm);
            if ok != 0 { println!("[+] Servico parado."); 0 } else { 1 }
        },
        "status" => unsafe {
            let scm = OpenSCManagerW(ptr::null(), ptr::null(), SC_MANAGER_CONNECT);
            if scm.is_null() {
                println!("[-] Windows SCM inacessivel.");
                return 1;
            }
            let svc = OpenServiceW(scm, sname.as_ptr(), SERVICE_QUERY_STATUS);
            if svc.is_null() {
                CloseServiceHandle(scm);
                println!("[-] Servico 'TheFluxFvmService' nao instalado (pipe ativo: {}).", if is_active() { "sim" } else { "nao" });
                return 1;
            }
            let mut st: SERVICE_STATUS = std::mem::zeroed();
            let ok = QueryServiceStatus(svc, &mut st);
            CloseServiceHandle(svc);
            CloseServiceHandle(scm);
            if ok == 0 { return 1; }
            let lbl = match st.dwCurrentState {
                SERVICE_RUNNING => "RUNNING",
                SERVICE_STOPPED => "STOPPED",
                SERVICE_START_PENDING => "START_PENDING",
                SERVICE_STOP_PENDING => "STOP_PENDING",
                _ => "UNKNOWN",
            };
            println!("[*] TheFluxFvmService: {} (Pipe: {})", lbl, PIPE_NAME_A);
            if st.dwCurrentState == SERVICE_RUNNING { 0 } else { 1 }
        },
        "run" => unsafe {
            let tbl = [
                SERVICE_TABLE_ENTRYW { lpServiceName: sname.as_ptr(), lpServiceProc: Some(service_main) },
                SERVICE_TABLE_ENTRYW { lpServiceName: ptr::null(), lpServiceProc: None },
            ];
            if StartServiceCtrlDispatcherW(tbl.as_ptr()) != 0 { 0 } else { 1 }
        },
        _ => {
            eprintln!("[-] Acao de servico desconhecida: {}", action);
            1
        }
    }
}
