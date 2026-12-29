#![cfg(unix)]
#![allow(dead_code)]

use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::cache::fvm_cache_init;
use crate::service::{
    handle_request, init_server_state, ACTIVE_WORKERS, FLUX_IPC_MAGIC, FLUX_IPC_VERSION,
    FluxIpcResponse, IpcReqHdr, IpcRespHdr, RUNNING,
};

const FLUX_SYSTEM_SOCK_DIR: &str = "/run/theflux";
const FLUX_SYSTEM_SOCK_PATH: &str = "/run/theflux/fvm.sock";
const FLUX_SYSTEM_UNIT_PATH: &str = "/etc/systemd/system/theflux-fvm.service";
const FLUX_UNIT_NAME: &str = "theflux-fvm.service";

extern "C" {
    fn geteuid() -> u32;
}

fn resolve_user_mode(explicit_user: bool) -> bool {
    explicit_user || unsafe { geteuid() != 0 }
}

fn get_user_socket_path() -> String {
    if let Ok(xdg) = std::env::var("XDG_RUNTIME_DIR") {
        if !xdg.is_empty() && Path::new(&xdg).is_dir() {
            return format!("{}/theflux_fvm.sock", xdg);
        }
    }
    let uid = unsafe { geteuid() };
    format!("/tmp/theflux_fvm_{}.sock", uid)
}

pub fn get_endpoint(user_mode: bool) -> String {
    if let Ok(env_sock) = std::env::var("FLUX_FVM_SOCKET") {
        if !env_sock.is_empty() {
            return env_sock;
        }
    }
    if resolve_user_mode(user_mode) {
        get_user_socket_path()
    } else {
        FLUX_SYSTEM_SOCK_PATH.to_string()
    }
}

fn sd_notify(msg: &str) {
    if let Ok(nsock) = std::env::var("NOTIFY_SOCKET") {
        if !nsock.is_empty() {
            if let Ok(sock) = UnixDatagram::unbound() {
                let _ = sock.send_to(msg.as_bytes(), nsock);
            }
        }
    }
}

fn handle_client(mut stream: UnixStream, sock_path: &str) {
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
    if stream.read_exact(hdr_bytes).is_ok()
        && hdr.magic == FLUX_IPC_MAGIC
        && hdr.version == FLUX_IPC_VERSION
        && hdr.payload_len <= 64 * 1024 * 1024
    {
        let mut pay = vec![0u8; hdr.payload_len as usize];
        if hdr.payload_len == 0 || stream.read_exact(&mut pay).is_ok() {
            let (rh, out_stdout, out_stderr, do_stop) = handle_request(hdr, &pay);
            shutdown = do_stop;
            let rh_bytes = unsafe {
                std::slice::from_raw_parts(&rh as *const IpcRespHdr as *const u8, std::mem::size_of::<IpcRespHdr>())
            };
            let _ = stream.write_all(rh_bytes);
            if !out_stdout.is_empty() {
                let _ = stream.write_all(&out_stdout);
            }
            if !out_stderr.is_empty() {
                let _ = stream.write_all(&out_stderr);
            }
            let _ = stream.flush();
        }
    }
    ACTIVE_WORKERS.fetch_sub(1, Ordering::Relaxed);
    if shutdown {
        let _ = UnixStream::connect(sock_path);
    }
}

fn run_uds_server(sock_path: &str, is_system: bool) -> i32 {
    if is_system {
        let _ = fs::create_dir_all(FLUX_SYSTEM_SOCK_DIR);
    }
    let _ = fs::remove_file(sock_path);

    let listener = match UnixListener::bind(sock_path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("[-] Falha ao abrir socket {}: {}", sock_path, e);
            return 1;
        }
    };
    let mode = if is_system { 0o666 } else { 0o600 };
    let _ = fs::set_permissions(sock_path, fs::Permissions::from_mode(mode));

    fvm_cache_init(64);
    init_server_state(is_system);
    sd_notify("READY=1");

    for conn in listener.incoming() {
        if !RUNNING.load(Ordering::SeqCst) {
            break;
        }
        if let Ok(stream) = conn {
            let sp = sock_path.to_string();
            std::thread::spawn(move || handle_client(stream, &sp));
        }
    }

    sd_notify("STOPPING=1");
    let _ = fs::remove_file(sock_path);
    0
}

pub fn daemon_run(user_mode: bool) -> i32 {
    let ep = get_endpoint(user_mode);
    let is_sys = !resolve_user_mode(user_mode);
    println!("[+] TheFlux FVM v2 Daemon ativo em {} (PID {})", ep, std::process::id());
    run_uds_server(&ep, is_sys)
}

fn find_active_socket() -> Option<String> {
    if let Ok(env_sock) = std::env::var("FLUX_FVM_SOCKET") {
        if !env_sock.is_empty() && Path::new(&env_sock).exists() {
            return Some(env_sock);
        }
    }
    let user_sock = get_user_socket_path();
    if UnixStream::connect(&user_sock).is_ok() {
        return Some(user_sock);
    }
    if UnixStream::connect(FLUX_SYSTEM_SOCK_PATH).is_ok() {
        return Some(FLUX_SYSTEM_SOCK_PATH.to_string());
    }
    None
}

pub fn is_active() -> bool {
    find_active_socket().is_some()
}

pub fn ipc_roundtrip(opcode: u16, pay: &[u8], timeout_ms: u32) -> Result<FluxIpcResponse, i32> {
    let Some(ep) = find_active_socket() else {
        return Err(-2);
    };
    let mut stream = UnixStream::connect(&ep).map_err(|_| -2)?;
    let dur = Some(Duration::from_millis(timeout_ms.max(100) as u64));
    let _ = stream.set_read_timeout(dur);
    let _ = stream.set_write_timeout(dur);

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
    stream.write_all(hdr_bytes).map_err(|_| -3)?;
    if !pay.is_empty() {
        stream.write_all(pay).map_err(|_| -3)?;
    }
    stream.flush().map_err(|_| -3)?;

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
    stream.read_exact(rh_bytes).map_err(|_| -4)?;
    if rh.magic != FLUX_IPC_MAGIC {
        return Err(-4);
    }

    let mut sout = vec![0u8; rh.stdout_len as usize];
    if !sout.is_empty() {
        stream.read_exact(&mut sout).map_err(|_| -4)?;
    }
    let mut serr = vec![0u8; rh.stderr_len as usize];
    if !serr.is_empty() {
        stream.read_exact(&mut serr).map_err(|_| -4)?;
    }

    Ok(FluxIpcResponse {
        exit_code: rh.exit_code,
        flags: rh.flags,
        elapsed_us: rh.elapsed_us,
        instructions: rh.instructions,
        stdout_buf: sout,
        stderr_buf: serr,
    })
}

pub fn service_action(action: &str, exe_path: &str, user_mode: bool) -> i32 {
    let umode = resolve_user_mode(user_mode);
    match action {
        "run" => {
            let ep = get_endpoint(user_mode);
            run_uds_server(&ep, !umode)
        }
        "install" => {
            let unit_path = if umode {
                let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
                let dir = format!("{}/.config/systemd/user", home);
                let _ = fs::create_dir_all(&dir);
                format!("{}/{}", dir, FLUX_UNIT_NAME)
            } else {
                FLUX_SYSTEM_UNIT_PATH.to_string()
            };
            let user_flag = if umode { " --user" } else { "" };
            let content = format!(
                "[Unit]\nDescription=TheFlux FVM v2 Resident Service\nAfter=network.target\n\n[Service]\nType=notify\nExecStart=\"{}\" --service run{}\nRestart=on-failure\n\n[Install]\nWantedBy={}\n",
                exe_path,
                user_flag,
                if umode { "default.target" } else { "multi-user.target" }
            );
            if let Err(e) = fs::write(&unit_path, content) {
                eprintln!("[-] Falha ao gravar {}: {}", unit_path, e);
                return 1;
            }
            let _ = run_systemctl(umode, &["daemon-reload"]);
            let _ = run_systemctl(umode, &["enable", FLUX_UNIT_NAME]);
            println!("[+] Unit systemd instalada em {}", unit_path);
            0
        }
        "uninstall" => {
            let _ = run_systemctl(umode, &["stop", FLUX_UNIT_NAME]);
            let _ = run_systemctl(umode, &["disable", FLUX_UNIT_NAME]);
            let unit_path = if umode {
                let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
                format!("{}/.config/systemd/user/{}", home, FLUX_UNIT_NAME)
            } else {
                FLUX_SYSTEM_UNIT_PATH.to_string()
            };
            let _ = fs::remove_file(&unit_path);
            let _ = run_systemctl(umode, &["daemon-reload"]);
            0
        }
        "start" => run_systemctl(umode, &["start", FLUX_UNIT_NAME]),
        "stop" => run_systemctl(umode, &["stop", FLUX_UNIT_NAME]),
        "status" => run_systemctl(umode, &["status", FLUX_UNIT_NAME]),
        _ => {
            eprintln!("[-] Acao de servico desconhecida: {}", action);
            1
        }
    }
}

fn run_systemctl(user_mode: bool, args: &[&str]) -> i32 {
    let mut cmd = Command::new("systemctl");
    if user_mode {
        cmd.arg("--user");
    }
    cmd.args(args);
    match cmd.status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(_) => 1,
    }
}
