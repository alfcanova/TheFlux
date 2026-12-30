# TheFlux v1.2.0 Release Notes

> **Release Date**: December 2026  
> **Version**: `1.2.0` — *100% Rust Runtime & VM v2, Real RAM `LowLevelStdLib`, Native Polyglot Interoperability (11 Languages), Real StdLibs & 100% Multi-Suite Compliance*  
> **Status**: Stable / Zero Simulation (Stage-0 Rust Freeze for v1.3.0 Pure-`.flux` Runtime Transition)  
> **License**: GNU General Public License v3.0 (GPL-3.0)  
> **Consolidated Runtime ABI**: `627` exported symbols in [`runtime/abi_baseline_symbols.txt`](file:///D:/Projetos/TheFlux/runtime/abi_baseline_symbols.txt)  
> **W3C WebAssembly Compliance (`.wast`)**: **486 / 486 files** (**138,599 / 138,599 W3C directives = 100.00%** — WA-1.0 `73/73`, WA-2.0 `148/148`, WA-3.0 `265/265`)  
> **Internal Multi-Backend Compliance (`ALL`)**: **2,342 / 2,342 programs** (**23,420 / 23,420 green sub-checks = 100.00%** — CA `396/396`, NR `205/205`, SA `1,741/1,741`)  
> **External WebAssembly Parity (`WASMER`)**: **2,342 / 2,342 programs green = 100.00%** (`347/347` pure WASI `✅` in CA + `205/205` NR + `1,741/1,741` SA)

---

## 🌟 1. Executive Summary: Consolidation of Version 1.2.0

Version **1.2.0** completes the full migration of TheFlux's native runtime infrastructure to **Rust**, eliminates all map-based simulations and stubs across low-level and high-level standard libraries, and introduces **native polyglot interoperability** directly in the **TheFlux** compiler:

1. **Complete Runtime & VM v2 Migration to Rust (`libfluxrt` & `fluxvm`)**:
   - The entire modular runtime (`fluxrt`) and binary FVM v2 bytecode engine (`fluxvm`) now live in the Rust workspace at [`runtime/Cargo.toml`](file:///D:/Projetos/TheFlux/runtime/Cargo.toml), while legacy C/H runtime and C VM sources have been archived under [`Deprecated/runtime/`](file:///D:/Projetos/TheFlux/Deprecated/runtime/).
   - Full **627 ABI symbol** coverage tracked in [`runtime/abi_baseline_symbols.txt`](file:///D:/Projetos/TheFlux/runtime/abi_baseline_symbols.txt), validated by [`fluxrt-abi-tests`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt-abi-tests/Cargo.toml) across Windows and Linux (`x86_64`, `aarch64`, and `riscv64`), including real CPU/ISA/RAM/GPU VRAM probing ([`hw_probe.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/sys/hw_probe.rs), [`OsHardware.fdsl`](file:///D:/Projetos/TheFlux/stdlib/OsStdLib/OsHardware.fdsl), [`ExampleOfHardwareDetection.flux`](file:///D:/Projetos/TheFlux/examples/Canon/ExampleOfHardwareDetection.flux)).
2. **100% Real `LowLevelStdLib` (Zero Simulation), `unsafe`, `repr(C)` & `extern`**:
   - Permanently removed the `map`-based simulation previously used in `LowLevelMemoryAccess`, `LowLevelBlockMemory`, and `LowLevelBuffer`.
   - Consolidated **18 real modules** in [`stdlib/LowLevelStdLib/`](file:///D:/Projetos/TheFlux/stdlib/LowLevelStdLib/LowLevelStdLib.fdsl), providing unmanaged memory allocation, raw loads/stores, hardware atomics, thread-local storage (TLS), CPU intrinsics (`CPUID`, `XGETBV`, `RDTSC`, `MRS`/`CSR`), dynamic FFI dispatch, and OS bindings (`SysLibc`, `SysPosix`, `SysWin32`) backed by [`low.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/low.rs) and [`low_ext.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/low_ext.rs).
   - Static enforcement of explicit `unsafe { ... }` blocks (`SEM017`), compiler-computed `repr(C)` struct layouts, and explicit compile-time WebAssembly target guards for physical CPU instructions (`SEM018`) and host OS ABI calls (`SEM019`).
3. **Native Polyglot Toolchain Engine (11 Languages + `fluxbuilder --polyglot-probe`)**:
   - Added [`ForeignUnitExtractor.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/polyglot/ForeignUnitExtractor.fdsl) and [`PolyglotToolchain.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/polyglot/PolyglotToolchain.fdsl) under [`src/CompilerLib/polyglot/`](file:///D:/Projetos/TheFlux/src/CompilerLib/polyglot/), driving real native system compilers for **C, C++, Rust, Zig, Pascal, Fortran, NASM, ASM, Go, CUDA, and Python** (emitting explicit `POLY001`/`POLY002`/`POLY003` errors when a toolchain is missing or incompatible, with zero simulation).
   - Expanded the canonical test suite by **+16 new examples** (from `380` to **`396`** in [`examples/Canon/`](file:///D:/Projetos/TheFlux/examples/Canon/)) covering polyglot integration across all 11 languages and real `LowLevelStdLib` contracts.
4. **Real Implementations Replacing High-Level StdLib Stubs (Milestone 3)**:
   - Delivered real implementations across [`HashStdLib`](file:///D:/Projetos/TheFlux/stdlib/HashStdLib/HashStdLib.fdsl) (MD2/MD4/MD5/SHA-1/SHA-2/RIPEMD/SHA-3/Keccak/BLAKE2/BLAKE3/Ascon), [`NetStdLib`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/net.rs) (real TCP/UDP/DNS/HTTP sockets), [`StructStdLib`](file:///D:/Projetos/TheFlux/stdlib/StructStdLib/StructMemory.fdsl) (compiler-derived struct layout via `stdStructMetaPacked`), [`RuntimeStdLib`](file:///D:/Projetos/TheFlux/stdlib/RuntimeStdLib/RuntimeMemory.fdsl), [`DslStdLib`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/dsl.rs), [`GfxStdLib`](file:///D:/Projetos/TheFlux/stdlib/GfxStdLib/GfxInput.fdsl)/[`GuiStdLib`](file:///D:/Projetos/TheFlux/stdlib/GuiStdLib/GuiState.fdsl), and [`NativeGfxStdLib`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/gfx.rs) (Win32 GDI + SoftCanvas on Windows, and X11 via `dlopen("libX11.so.6")` + headless SoftCanvas framebuffer on Linux/POSIX).
5. **Tri-State Compliance Reporting (`🟦 Disabled / Not Applicable`) & Unified `1.2.0` Toolchain**:
   - Introduced the `🟦` non-applicable status across [`compliance_common.py`](file:///D:/Projetos/TheFlux/examples/compliance_common.py), [`00_compliance_wast.py`](file:///D:/Projetos/TheFlux/examples/00_compliance_wast.py), [`01_compliance_all.py`](file:///D:/Projetos/TheFlux/examples/01_compliance_all.py), and [`02_compliance_wasmer.py`](file:///D:/Projetos/TheFlux/examples/02_compliance_wasmer.py), along with `[done/total]` console progress numbering and dedicated summary tables.
   - Unified all version identifiers to `1.2.0` across the compiler, Rust runtime/VM crates, and all **7 CLI tools** (`fluxbuilder`, `fluxfmt`, `fluxlinter`, `fluxlsp`, `fluxvm`, `fluxwas`, `fluxwast`).

```mermaid
flowchart TD
    subgraph Polyglot["Native Polyglot Interoperability (11 Languages)"]
        P_Src["extern / foreign / inline / polyglot.toml"] --> P_Extract["ForeignUnitExtractor.fdsl"]
        P_Extract --> P_Tool["PolyglotToolchain.fdsl (clang, clang++, rustc, zig, fpc, flang, nasm, go, nvcc, python)"]
    end

    subgraph CoreV12["Rust Core + Real LowLevelStdLib (v1.2.0)"]
        LL["stdlib/LowLevelStdLib/ (18 real modules, zero map)"] --> LLVM["LlvmBackend + WasSharedLowLevel"]
        P_Tool --> LLVM
        LLVM --> RT["runtime/crates/fluxrt (627 ABI symbols)"]
        LLVM --> VM["runtime/crates/fluxvm (FVM v2 FLXB)"]
    end

    subgraph Cert["100% Multi-Suite Certification"]
        RT --> ALL["ALL: 2,342/2,342 programs (CA 396, NR 205, SA 1,741)"]
        VM --> ALL
        LLVM --> WAST["WAST W3C: 486/486 files (138,599 asserts)"]
        LLVM --> WASMER["WASMER: 2,342/2,342 programs (347/347 pure WASI)"]
    end
```

---

## 🔧 2. Technical Breakdown

### 2.1 Rust Workspace (`fluxrt`, `fluxvm` v2, `fluxrt-abi-tests`)

- **Modular Runtime `fluxrt` at [`runtime/crates/fluxrt/src/`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/lib.rs)**:
  - Native collections (`list.rs`, `map.rs`, `set.rs`, `tensor.rs`), memory management (`arc.rs`, `arena.rs`, `probe.rs`), string handling (`strings/`), I/O (`console.rs`, `dir.rs`, `file.rs`), core value/panic subsystem (`core/`), and new low-level ABI subsystems (`low.rs`, `low_ext.rs`).
  - Hardware and architecture probing (`sys/arch.rs`, `sys/hw_probe.rs`, `sys/process.rs`, `sys/time.rs`) with cross-compilation scripts in [`scripts/`](file:///D:/Projetos/TheFlux/scripts/cross_populate_wsl.sh) targeting `x86_64`, `aarch64`, and `riscv64`.
- **Virtual Machine `fluxvm` v2 at [`runtime/crates/fluxvm/src/`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs)**:
  - Binary `FLXB v2` loader (`loader.rs`), execution engine & cache (`engine.rs`, `cache.rs`), intrinsics dispatch (`intrinsics.rs`, `intrinsics_table.rs`), and resident Windows SCM service / POSIX daemon support (`service/windows.rs`, `service/posix.rs`).
- **ABI Verification Suite ([`runtime/crates/fluxrt-abi-tests/`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt-abi-tests/src/lib.rs))**:
  - Automated `cargo test` coverage for runtime ABI stability and extended low-level primitives in [`m2_low_ext_tests.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt-abi-tests/src/m2_low_ext_tests.rs).

### 2.2 Real `LowLevelStdLib`, `unsafe`, `repr(C)` & Semantic Diagnostics

- **Zero Simulation Across Low-Level Modules**:
  - All 18 files in [`stdlib/LowLevelStdLib/`](file:///D:/Projetos/TheFlux/stdlib/LowLevelStdLib/LowLevelStdLib.fdsl) (`LowLevelRawMem.fdsl`, `LowLevelAtomics.fdsl`, `LowLevelTls.fdsl`, `LowLevelCpuIntrinsic.fdsl`, `LowLevelPolyglot.fdsl`, `LowLevelSysLibc.fdsl`, `LowLevelSysPosix.fdsl`, `LowLevelSysWin32.fdsl`, `LowLevelMemoryAccess.fdsl`, `LowLevelBlockMemory.fdsl`, `LowLevelBuffer.fdsl`, `LowLevelAlignment.fdsl`, `LowLevelBitInspection.fdsl`, `LowLevelBitwise.fdsl`, `LowLevelConstants.fdsl`, `LowLevelEndianness.fdsl`, `LowLevelShiftRotate.fdsl`) execute against real memory and native hardware/OS operations via LLVM lowering, Wasm-safe shared helpers ([`WasSharedLowLevel.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/was/WasSharedLowLevel.fdsl)), and `fluxrt`.
- **New Compiler Diagnostics in [`DiagnosticCatalog.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/semantic/DiagnosticCatalog.fdsl)**:
  - `SEM017 [UNSAFE_REQUIRED]`: Requires explicit `unsafe { ... }` blocks for raw memory, atomic, TLS, and FFI/ASM calls ([`ExampleOfError_SEM017_UnsafeRequired.flux`](file:///D:/Projetos/TheFlux/examples/Canon/ExampleOfError_SEM017_UnsafeRequired.flux)).
  - `SEM018 [WASM_UNSUPPORTED_HW_OP]`: Explicitly blocks physical CPU instructions (`inline "asm"`, `CPUID`, `XGETBV`, `RDTSC`, `MRS`/`CSR`) when targeting WebAssembly (`wat-*`/`was-*`).
  - `SEM019 [WASM_UNSUPPORTED_HOST_ABI]`: Explicitly blocks native host OS APIs (Win32/POSIX/`dylib`/`extern`) inside the WebAssembly sandbox.
  - `POLY001 [POLYGLOT_TOOLCHAIN_MISSING]`, `POLY002 [POLYGLOT_COMPILE_ERROR]`, `POLY003 [FOREIGN_UNSUPPORTED_TARGET]`: Dedicated diagnostics for polyglot compilation and target compatibility.

### 2.3 Native Polyglot Integration & New Canonical Examples

- **11 Normalized Languages in [`PolyglotToolchain.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/polyglot/PolyglotToolchain.fdsl)**:
  - `c`, `cpp`, `rust`, `zig`, `pascal`, `fortran`, `nasm`, `asm`, `go`, `cuda`, `python`.
  - System toolchain inspection via `fluxbuilder --polyglot-probe` and configuration via `--foreign-cc` / `polyglot.toml`.
- **16 New Canonical Examples in [`examples/Canon/`](file:///D:/Projetos/TheFlux/examples/Canon/)**:
  - `ExampleOfError_SEM017_UnsafeRequired.flux`, `ExampleOfLowLevelFfiAndStructs.flux`
  - Polyglot examples (9): `ExampleOfPolyglotAsm.flux`, `ExampleOfPolyglotCuda.flux`, `ExampleOfPolyglotExternalFile.flux` (+ [`poly_external_helper.c`](file:///D:/Projetos/TheFlux/examples/Canon/poly_external_helper.c)), `ExampleOfPolyglotFortran.flux`, `ExampleOfPolyglotGo.flux`, `ExampleOfPolyglotIntegration.flux`, `ExampleOfPolyglotNasm.flux`, `ExampleOfPolyglotPascal.flux`, `ExampleOfPolyglotPython.flux`
  - `LowLevelStdLib` real-memory/hardware contracts (5): `ExampleOfUseLowLevelStdLib_LowLevelRawMemContract.flux`, `LowLevelAtomicsContract.flux`, `LowLevelTlsContract.flux`, `LowLevelCpuIntrinsicContract.flux`, `LowLevelPolyglotContract.flux`

### 2.4 Real High-Level StdLibs & Unified `1.2.0` Toolchain

- **Real StdLibs**: Hashing & cryptography in [`HashCryptoSha.fdsl`](file:///D:/Projetos/TheFlux/stdlib/HashStdLib/HashCryptoSha.fdsl) + [`HashCryptoModern.fdsl`](file:///D:/Projetos/TheFlux/stdlib/HashStdLib/HashCryptoModern.fdsl); TCP/UDP/DNS/HTTP sockets in [`net.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/net.rs); compiler-backed struct size/alignment/offset inspection in [`StructMemory.fdsl`](file:///D:/Projetos/TheFlux/stdlib/StructStdLib/StructMemory.fdsl); real runtime memory metrics in [`RuntimeMemory.fdsl`](file:///D:/Projetos/TheFlux/stdlib/RuntimeStdLib/RuntimeMemory.fdsl); DSL runtime + ThreadStdLib in [`dsl.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/dsl.rs); real input/UI/graphics backends (Win32 GDI + SoftCanvas on Windows, X11 `libX11.so.6` + headless SoftCanvas on Linux/POSIX) in [`gfx.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/gfx.rs).
- **Synchronized `1.2.0` Compiler, Runtime & CLI Tools**:
  - [`src/version.md`](file:///D:/Projetos/TheFlux/src/version.md), [`src/main.flux`](file:///D:/Projetos/TheFlux/src/main.flux), [`InterpBackend.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/interp/InterpBackend.fdsl), [`StdLibBridge.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/interp/StdLibBridge.fdsl), [`WasSharedStdlib.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/was/WasSharedStdlib.fdsl), [`runtime/Cargo.toml`](file:///D:/Projetos/TheFlux/runtime/Cargo.toml), [`runtime.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/runtime.rs), [`intrinsics.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/intrinsics.rs), [`main.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs) (`fluxvm`), and all 7 CLI tools under `src/tools/*`: `fluxbuilder`, `fluxfmt`, `fluxlinter`, `fluxlsp`, `fluxvm`, `fluxwas`, and `fluxwast` (aligned from `1.0.0` to `1.2.0`).

---

## 📊 3. Certified Multi-Suite Compliance Matrix (100% Green)

> **`🟦` (Not Applicable / Disabled) Convention**: Checks structurally unsupported on a specific target (such as `POLY003`/`SEM018`/`SEM019` under WebAssembly, or `HOST_ABI_UNSUPPORTED` in standalone WASI runners) are explicitly reported in dedicated `🟦` sections and separated from both passed (`✅`) and failed (`❌`) counts, achieving **0 regressions** and **0 errors**.

### 3.1 W3C Official WebAssembly `.wast` Suites (`compliance_WAST_ALL01.md`)

| W3C Suite | `.wast` Files | Positive Modules + Roundtrip (`mod`/`rt`) | Rejections (`mal` / `inv`) | Linking (`lnk`) | Executions & Assertions (`exec`) | Total Directives (`asserts`) | Status |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **WA-1.0** (`vendor/wa-1.0/test/core/`) | **73 / 73** | `780` / `780` | `1,091` / `989` | `105` | `16,305` | **19,270 / 19,270** (`100.00%`) | ✅ |
| **WA-2.0** (`vendor/wa-2.0/test/core/`) | **148 / 148** | `1,599` / `1,599` | `1,810` / `2,146` | `105` | `48,346` | **54,006 / 54,006** (`100.00%`) | ✅ |
| **WA-3.0** (`vendor/wa-3.0/test/`) | **265 / 265** | `2,246` / `2,246` | `1,966` / `2,722` | `281` | `58,108` | **65,323 / 65,323** (`100.00%`) | ✅ |
| **Consolidated W3C WAST** | **486 / 486** | `4,625` / `4,625` | `4,867` / `5,857` | `491` | `122,759` | **138,599 / 138,599** (`100.00%`) | ✅ |

### 3.2 Internal Multi-Backend Compliance (`01_compliance_all.py`)

| Suite | Files | `in` | `vm+vmr` | `llvm` | `wat/was 1.0` | `wat/was 2.0` | `wat/was 3.0` | Green Sub-Checks | Regressions |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **CA — Canon** | **396 / 396** | `395✅` `1🟦` | `395✅` `1🟦` | `396✅` | `384✅` `12🟦` | `384✅` `12🟦` | `384✅` `12🟦` | **3,960 / 3,960** (`100.00%`, `75🟦`) | `0` |
| **NR — Numerical Recipes** | **205 / 205** | `205✅` | `205✅` | `205✅` | `205✅` | `205✅` | `205✅` | **2,050 / 2,050** (`100.00%`) | `0` |
| **SA — Scientific Algorithms** | **1,741 / 1,741** | `1,741✅` | `1,741✅` | `1,741✅` | `1,741✅` | `1,741✅` | `1,741✅` | **17,410 / 17,410** (`100.00%`) | `0` |
| **Consolidated Total (`ALL`)** | **2,342 / 2,342** | **2,342** | **2,342** | **2,342** | **2,342** | **2,342** | **2,342** | **23,420 / 23,420** (`100.00%`) | **`0`** |

### 3.3 External Wasm Runners & Validators Parity (`02_compliance_wasmer.py`)

| Suite | Files | Pure WASI `✅` | Internal VMs (`Was1Vm`/`Was2Vm`/`Was3Vm`) | External Runners (`wasmer` + `node`) | Validators (`WABT 1.0/2.0` + `wasm-tools 3.0`) | Status |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **CA — Canon** | **396 / 396** | **347 / 347** | `384✅` `12🟦` | `335✅` `61🟦` (`49 HOST_ABI` + `12 TGT`) | `384✅` `12🟦` | ✅ (`100.00%`, `0 ❌`) |
| **NR — Numerical Recipes** | **205 / 205** | **205 / 205** | `205✅` | `205✅` | `205✅` | ✅ (`100.00%`, `0 ❌`) |
| **SA — Scientific Algorithms** | **1,741 / 1,741** | **1,741 / 1,741** | `1,741✅` | `1,741✅` | `1,741✅` | ✅ (`100.00%`, `0 ❌`) |

---

## 🛠️ 4. Validating Version 1.2.0

```powershell
# 1. Run unit and ABI verification tests on the Rust workspace
cargo test --manifest-path runtime\Cargo.toml

# 2. Rebuild Rust runtime, compiler deterministic fixpoint, and CLI tools in bin/
.\scripts\bootstrap.bat

# 3. Verify --version outputs and native polyglot toolchain probing
foreach ($tool in 'fluxc','fluxvm','fluxbuilder','fluxfmt','fluxlinter','fluxlsp','fluxwas','fluxwast') {
    & ".\bin\$tool.exe" --version
}
.\bin\fluxbuilder.exe --polyglot-probe

# 4. Run full compliance suites and documentation i18n parity checks
python examples/00_compliance_wast.py --jobs 6
python examples/01_compliance_all.py --ca --jobs 6
python examples/02_compliance_wasmer.py --ca --jobs 6
python scripts/docs/check_i18n_parity.py
```

---

## 📋 5. Next Steps (`Milestone 5 — v1.3.0`)

The Stage-0 Rust foundation solidified in `1.2.0` prepares the next release (**v1.3.0**):
- Adding `--freestanding` (`SEM016`), `--lib`, `--emit-obj`, C-ABI `export "<abi>"` without `%flux.result` wrappers, and `i128` compiler-rt builtins (`__divti3..__udivmodti4`).
- Porting all **627 ABI symbols** of the runtime and `fluxvm` v2 engine into pure `.fdsl`/`.flux` under `runtime_flux/`, archiving the Rust runtime into `Deprecated/runtime_rust/` once deterministic fixpoint is certified across `x86_64`, `aarch64`, and `riscv64`.

---

*TheFlux Core Engineering Team — December 2026.*
