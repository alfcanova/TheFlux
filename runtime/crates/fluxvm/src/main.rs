mod bytecode;
mod cache;
mod engine;
mod intrinsics;
mod loader;
mod service;

use std::ffi::{c_char, CString};
use std::io::{self, IsTerminal, Read, Write};
use std::path::Path;
use std::process;
use std::time::Instant;

use engine::execute_module;
use loader::load_module_from_file;

extern "C" {
    fn flux_runtime_init_args(argc: i32, argv: *const *const c_char);
}

fn init_fluxrt_args(args: &[String]) {
    let c_args: Vec<CString> = args
        .iter()
        .map(|s| CString::new(s.as_str()).unwrap_or_else(|_| CString::new("").unwrap()))
        .collect();
    let ptrs: &'static [*const c_char] = Box::leak(
        c_args.iter().map(|s| s.as_ptr()).collect::<Vec<_>>().into_boxed_slice(),
    );
    // Keep c_args alive for the entire process lifetime so flux_core_get_argv() never dangles
    std::mem::forget(c_args);
    unsafe {
        flux_runtime_init_args(ptrs.len() as i32, ptrs.as_ptr());
    }
}

fn print_usage() {
    println!("TheFlux Fast Virtual Machine v2 (fluxvm) — v1.1.0");
    println!("Format: FLXB v2 (Register-Based Binary Bytecode)\n");
    println!("Usage:");
    println!("  fluxvm <file.fvmbc> [args...]        Execute (auto-detects resident service; local fallback)");
    println!("  fluxvm --local <file.fvmbc> [args]   Force standalone local execution (bypass service)");
    println!("  fluxvm --inject <file.fvmbc> [args]  Force IPC injection into active resident service");
    println!("  fluxvm --daemon [--user]             Run resident IPC daemon (zero-install mode)");
    println!("  fluxvm --service <action> [--user]   Manage OS service (Windows SCM / Linux systemd):");
    println!("                                         install | uninstall | start | stop | status | run");
    println!("  fluxvm --status | --ping             Check resident service liveness and IPC RTT");
    println!("  fluxvm --stats                       Show live daemon telemetry and LRU cache metrics");
    println!("  fluxvm --cache-clear                 Flush resident LRU module cache");
    println!("  fluxvm --stop                        Gracefully stop running daemon/service");
    println!("  fluxvm --bench <file.fvmbc> [-n N]   Run N-iteration execution latency benchmark");
    println!("  fluxvm --stdin <text> ...            Pass explicit stdin string to program");
    println!("  fluxvm --version | -v                Show FVM v2 version");
}

fn read_piped_stdin_if_any() -> Option<String> {
    if io::stdin().is_terminal() {
        return None;
    }
    let mut buf = Vec::new();
    if io::stdin().take(16 * 1024 * 1024).read_to_end(&mut buf).ok()? == 0 {
        return None;
    }
    Some(String::from_utf8_lossy(&buf).into_owned())
}

fn run_local_file(
    path: &str,
    stdin_text: Option<&str>,
    prog_argv: &[String],
    quiet: bool,
) -> (i32, u64) {
    let t0 = Instant::now();
    let mod_ref = match load_module_from_file(Path::new(path)) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("[FVM] Error: {}", e);
            return (1, 0);
        }
    };
    let res = execute_module(&mod_ref, stdin_text, prog_argv, quiet);
    (res.exit_code, t0.elapsed().as_micros() as u64)
}

fn run_ipc_file(
    path: &str,
    stdin_text: Option<&str>,
    prog_argv: &[String],
    quiet: bool,
) -> Result<(i32, bool, u64), i32> {
    let t0 = Instant::now();
    let abs_p = std::fs::canonicalize(path)
        .unwrap_or_else(|_| Path::new(path).to_path_buf())
        .to_string_lossy()
        .into_owned();
    let cwd = std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    let piped = if stdin_text.is_none() && !quiet {
        read_piped_stdin_if_any()
    } else {
        None
    };
    let eff_stdin = stdin_text.or(piped.as_deref());

    let resp = service::ipc_exec_path(&abs_p, &cwd, prog_argv, eff_stdin, 5000)?;
    if !quiet {
        if !resp.stdout_buf.is_empty() {
            let mut out = io::stdout().lock();
            let _ = out.write_all(&resp.stdout_buf);
            let _ = out.flush();
        }
        if !resp.stderr_buf.is_empty() {
            let mut err = io::stderr().lock();
            let _ = err.write_all(&resp.stderr_buf);
            let _ = err.flush();
        }
    }
    let cache_hit = (resp.flags & 1) != 0;
    Ok((resp.exit_code, cache_hit, t0.elapsed().as_micros() as u64))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    init_fluxrt_args(&args);

    if args.len() < 2 {
        print_usage();
        return;
    }

    let mut flag_local = false;
    let mut flag_inject = false;
    let mut flag_daemon = false;
    let mut flag_user = false;
    let mut flag_bench = false;
    let mut bench_iters: usize = 100;
    let mut service_act: Option<String> = None;
    let mut stdin_text: Option<String> = None;
    let mut file_path: Option<String> = None;
    let mut prog_argv: Vec<String> = Vec::new();

    let mut i = 1;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "--help" | "-h" => {
                print_usage();
                return;
            }
            "--version" | "-v" => {
                println!("TheFlux FVM v2 (fluxvm) 1.1.0 [FLXB v2]");
                return;
            }
            "--local" => flag_local = true,
            "--inject" => flag_inject = true,
            "--daemon" => flag_daemon = true,
            "--user" => flag_user = true,
            "--bench" => flag_bench = true,
            "-n" if i + 1 < args.len() => {
                i += 1;
                bench_iters = args[i].parse::<usize>().unwrap_or(100).max(1);
            }
            "--stdin" if i + 1 < args.len() => {
                i += 1;
                stdin_text = Some(args[i].clone());
            }
            "--service" if i + 1 < args.len() => {
                i += 1;
                service_act = Some(args[i].clone());
            }
            "--status" | "--ping" => {
                match service::ipc_ping(500) {
                    Ok(rtt) => {
                        let _ep = service::get_endpoint(flag_user);
                        println!("[+] TheFlux FVM v2 Service: ACTIVE (RTT: {} us)", rtt);
                        return;
                    }
                    Err(_) => {
                        println!("[-] TheFlux FVM v2 Service: INACTIVE");
                        process::exit(1);
                    }
                }
            }
            "--stats" => {
                let Ok(st) = service::ipc_stats(1000) else {
                    eprintln!("[-] TheFlux FVM v2 Service nao esta ativo.");
                    process::exit(1);
                };
                let total_lookups = st.cache_hits + st.cache_misses;
                let hit_rate = if total_lookups > 0 {
                    100.0 * (st.cache_hits as f64) / (total_lookups as f64)
                } else {
                    0.0
                };
                println!("TheFlux FVM v2 Service — Telemetry");
                println!("  PID             : {} ({})", st.pid, if st.is_system_service != 0 { "system" } else { "user" });
                println!("  Uptime          : {} s", st.uptime_sec);
                println!("  Total Requests  : {}", st.total_requests);
                println!("  Active Workers  : {}", st.active_workers);
                println!("  Cached Modules  : {}", st.cached_modules);
                println!("  Cache Hits      : {} ({:.1}%)", st.cache_hits, hit_rate);
                println!("  Cache Misses    : {}", st.cache_misses);
                return;
            }
            "--cache-clear" => {
                if service::ipc_cache_clear(1000).is_ok() {
                    println!("[+] Cache LRU de modulos limpo com sucesso.");
                    return;
                }
                eprintln!("[-] Servico FVM v2 nao esta ativo.");
                process::exit(1);
            }
            "--stop" => {
                if service::ipc_shutdown(1500).is_ok() {
                    println!("[+] Sinal de encerramento enviado ao servico FVM v2.");
                    return;
                }
                eprintln!("[-] Nenhum daemon/servico FVM v2 ativo.");
                process::exit(1);
            }
            _ if !a.starts_with('-') => {
                file_path = Some(a.clone());
                if flag_bench {
                    let mut j = i + 1;
                    while j < args.len() {
                        if args[j] == "-n" && j + 1 < args.len() {
                            j += 1;
                            bench_iters = args[j].parse::<usize>().unwrap_or(100).max(1);
                        } else if args[j] == "--local" {
                            flag_local = true;
                        } else if args[j] == "--inject" {
                            flag_inject = true;
                        }
                        j += 1;
                    }
                } else {
                    prog_argv = args[i + 1..].to_vec();
                }
                break;
            }
            _ => {}
        }
        i += 1;
    }

    if let Some(act) = service_act {
        let self_exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| args[0].clone());
        process::exit(service::service_action(&act, &self_exe, flag_user));
    }

    if flag_daemon {
        process::exit(service::daemon_run(flag_user));
    }

    let Some(path) = file_path else {
        eprintln!("[FVM] Error: no .fvmbc file specified.");
        process::exit(1);
    };

    if flag_bench {
        let use_service = !flag_local && (flag_inject || service::is_active());
        let mut samples = Vec::with_capacity(bench_iters);
        let mut sum: u64 = 0;
        let mut hits: usize = 0;
        for _ in 0..bench_iters {
            let dt = if use_service {
                match run_ipc_file(&path, stdin_text.as_deref(), &prog_argv, true) {
                    Ok((_, hit, us)) => {
                        if hit {
                            hits += 1;
                        }
                        us
                    }
                    Err(_) => {
                        eprintln!("[-] Falha IPC durante benchmark.");
                        process::exit(1);
                    }
                }
            } else {
                run_local_file(&path, stdin_text.as_deref(), &prog_argv, true).1
            };
            samples.push(dt);
            sum += dt;
        }
        let cold_us = samples[0];
        samples.sort_unstable();
        let p50 = samples[bench_iters / 2];
        let p99 = samples[(bench_iters * 99) / 100];
        let avg = (sum as f64) / (bench_iters as f64);
        let ops_s = if avg > 0.0 { 1_000_000.0 / avg } else { 0.0 };
        println!(
            "FVM v2 Benchmark ({}) — {}",
            if use_service { "RESIDENT SERVICE IPC" } else { "LOCAL STANDALONE" },
            path
        );
        println!("  Iterations : {} (cache hits: {})", bench_iters, hits);
        println!("  Cold (1st) : {} us", cold_us);
        println!("  Min / Avg  : {} us / {:.1} us", samples[0], avg);
        println!("  p50 / p99  : {} us / {} us", p50, p99);
        println!("  Throughput : {:.1} execs/sec", ops_s);
        return;
    }

    if flag_inject {
        match run_ipc_file(&path, stdin_text.as_deref(), &prog_argv, false) {
            Ok((rc, _, _)) => process::exit(rc),
            Err(_) => {
                eprintln!("[-] Servico FVM v2 nao esta ativo. Inicie com 'fluxvm --daemon' ou 'fluxvm --service start'.");
                process::exit(1);
            }
        }
    }

    if !flag_local && service::is_active() {
        if let Ok((rc, _, _)) = run_ipc_file(&path, stdin_text.as_deref(), &prog_argv, false) {
            process::exit(rc);
        }
    }

    let (rc, _) = run_local_file(&path, stdin_text.as_deref(), &prog_argv, false);
    process::exit(rc);
}
