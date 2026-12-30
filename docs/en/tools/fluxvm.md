# ⚡ `fluxvm` — fluxvm — Fast Virtual Machine FVM v2 (Rust Engine, IPC & OS Service)

> **Canonical Binary**: `bin/fluxvm.exe (Windows) / bin/fluxvm (Linux)`  
> **Source Code**: [`runtime/crates/fluxvm/src/main.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs)  
> **Official Version**: `v1.2.0`  
> **Status**: ✅ Certified across TheFlux v1.2.0 ecosystem

---

## 1. Overview and Capabilities

**`fluxvm`** is TheFlux's **2nd-Generation Fast Virtual Machine (FVM v2)**, fully implemented in **Rust** ([`runtime/crates/fluxvm/`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs)) linked against [`libfluxrt`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/lib.rs), alongside the self-hosted FDSL tool/client wrappers under [`src/tools/fluxvm/`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FluxVmTool.fdsl).

Replacing the legacy C v1 JSON VM, **FVM v2** executes register-based binary **`FLXB v2`** bytecode (`.fvmbc`), integrates an in-memory LRU module cache in daemon mode (`cache.rs`), and supports cross-platform low-latency IPC over **Windows Named Pipes** (`\\.\pipe\theflux_fvm` + Windows SCM service) and **Linux Unix Domain Sockets** / **`systemd`** (`/run/theflux/fvm.sock`, `$XDG_RUNTIME_DIR/theflux_fvm.sock`, or `/tmp/theflux_fvm_<uid>.sock`).

---

## 2. Operational Modes & Architecture

### 2.1 Internal Architecture of Crate `fluxvm` (Rust)
```mermaid
flowchart TD
    CLI["CLI Entrypoint (runtime/crates/fluxvm/src/main.rs)"] --> Mode{"Execution Mode"}
    Mode -->|Default auto-detect| Probe["Active Service Probe"]
    Mode -->|--local| Loader["FLXB v2 Binary Loader (loader.rs)"]
    Mode -->|--inject| IPC["FVMI v2 Binary IPC Client (service/mod.rs)"]
    Mode -->|--daemon / --service| Server["Resident Windows SCM / Linux systemd Daemon"]
    IPC <-->|Named Pipe or Unix Socket| Server
    Server --> Cache["LRU Module Cache (cache.rs)"]
    Cache --> Engine["Register VM Engine FvmOpV2 (engine.rs)"]
    Loader --> Engine
    Engine <--> Intr["Intrinsics & FFI Dispatch (intrinsics.rs / intrinsics_table.rs)"]
    Intr <--> FluxRt["libfluxrt (Rust Runtime ABI)"]
```

| Rust Module (`runtime/crates/fluxvm/src/`) | Responsibility |
|---|---|
| [`main.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs) | CLI entrypoint, flag parsing (`--local`, `--inject`, `--daemon`, `--service`, `--stats`, `--bench`), benchmarking, and fallback. |
| [`bytecode.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/bytecode.rs) | Definitions for `FvmOpV2` (`68` opcodes), `FvmInsnV2` (`8` bytes), `FvmVal` (`16` bytes), `FvmFuncV2`, and `FvmModuleV2`. |
| [`loader.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/loader.rs) | Binary `FLXB v2` validator and loader (`40`-byte header, string pool, `12`-byte constant pool, FNV-1a). |
| [`engine.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/engine.rs) | Register-based execution loop over all 68 opcodes. |
| [`cache.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/cache.rs) | Resident `Arc<FvmModuleV2>` LRU cache with hit/miss tracking. |
| [`intrinsics.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/intrinsics.rs) / [`intrinsics_table.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/intrinsics_table.rs) | StdLib intrinsics and dynamic FFI dispatch over `fluxrt`. |
| [`service/windows.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/service/windows.rs) / [`service/posix.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/service/posix.rs) | `FVMI v2` binary IPC, Windows SCM controller, and Linux `systemd` (`theflux-fvm.service`) management. |

### 2.2 Companion Guides
- **`FLXB v2`** binary specification & 68-opcode catalog: [`FvmBytecode.md`](FvmBytecode.md)
- Programmatic FDSL client (`FvmContract` / `FvmClient`): [`FvmClient.md`](FvmClient.md)

---

## 3. Input Specification and Command-Line Options

| Option / Flag | Argument | Description |
|---|---|---|
| `<file.fvmbc>` | `[args...]` | Executes `FLXB v2` bytecode (auto-detects resident service with local fallback) |
| `--local` | `<file.fvmbc> [args]` | Forces standalone local execution bypassing IPC |
| `--inject` | `<file.fvmbc> [args]` | Forces IPC dispatch into an active resident daemon/service |
| `--daemon` | `[--user]` | Runs resident IPC daemon in foreground (zero-install mode) |
| `--service` | `<install\|uninstall\|start\|stop\|status\|run> [--user]` | Manages native OS service (Windows SCM / Linux `systemd`) |
| `--status` / `--ping` | *none* | Probes resident service health and measures IPC RTT in microseconds |
| `--stats` | *none* | Prints live telemetry (uptime, requests, active workers, LRU hit rate) |
| `--cache-clear` | *none* | Flushes resident LRU module cache |
| `--stop` | *none* | Gracefully stops running daemon/service |
| `--bench` | `<file.fvmbc> [-n N]` | Runs `N`-iteration latency benchmark (default `100`: Cold, Min/Avg, p50/p99, execs/s) |
| `--stdin` | `<text>` | Injects explicit stdin text into the executed program |
| `-v`, `--version` | *none* | Prints `TheFlux FVM v2 (fluxvm) 1.2.0 [FLXB v2]` |
| `-h`, `--help` | *none* | Prints usage and options |

---

## 4. Return and Output Specifications

### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Success** | Bytecode exited `0` or service control command succeeded |
| `1` | **Error / Inactive Service** | Invalid/missing `.fvmbc`, or `--status`/`--stats`/`--inject` with no running service |

---

## 5. Canonical Usage Examples

```powershell
fluxc --target vm -o build\app examples\Canon\ExampleOfArithmetic.flux
fluxvm --local build\app.fvmbc
fluxvm --daemon
fluxvm --ping
fluxvm --bench build\app.fvmbc -n 500
```
