# TheFlux v1.1.0 Release Notes

> **Release Date**: December 2026  
> **Version**: `1.1.0` — *Unified WebAssembly 1.0 / 2.0 / 3.0 (100% W3C), Line Continuation, 3-Space Indentation, WASI Playground & Full Multi-Suite Certification*  
> **Status**: Stable / 100% Self-Hosted  
> **License**: GNU General Public License v3.0 (GPL-3.0)  
> **Official W3C Test Suite (`.wast`)**: **`486 / 486` files (`138,599 / 138,599` W3C assertions = 100.00%)** across `WA-1.0`, `WA-2.0`, and `WA-3.0`  
> **Internal Multi-Suite Compliance (`01_compliance_all.py`)**: **`2,325 / 2,325` programs (`100.00%`)** — CA `379/379` (`100%`), NR `205/205` (`100%`), SA `1,741/1,741` (`100%`)  
> **External Validation (`02_compliance_wasmer.py`)**: `WABT 1.0/2.0` & `wasm-tools 3.0` **`100%`** | `wasmer + node`: Pure WASI CA `338/338` (`100%`), NR `205/205` (`100%`), SA `1,741/1,741` (`100%`)

---

## 🌟 1. Executive Summary: Consolidating Version 1.1.0

Version **1.1.0** consolidates the full multi-version WebAssembly infrastructure (**1.0, 2.0, and 3.0**), achieves **100% compliance** across all canonical and scientific suites (**2,325 / 2,325 programs**) and the official W3C specification test suite (**486 / 486 `.wast` files**, **138,599 assertions**), standardizes 3-space indentation, implements logical line continuation, and integrates the `web_wasm` playground with the self-hosted compiler:

1. **Unified WebAssembly 1.0, 2.0, and 3.0 Engines (`was-1.0`, `was-2.0`, `was-3.0`)**:
   - Complete modular architecture under [`src/CompilerLib/backends/was/`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/was/) and [`src/CompilerLib/backends/wat/`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/wat/) with dedicated ASTs, WAT/binary codecs, validators, internal VMs, lowering, and runtimes for **WA-1.0**, **WA-2.0** (SIMD128, bulk memory, reference types), and **WA-3.0** (Memory64, WasmGC with `struct.new` / `Was3GcHeap`, Tail Calls `return_call`, Exception Handling `try_table`).
   - Added dedicated CLI tools [`bin/fluxwas.exe`](file:///D:/Projetos/TheFlux/bin/fluxwas.exe) ([`src/tools/fluxwas/`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/)) and [`bin/fluxwast.exe`](file:///D:/Projetos/TheFlux/bin/fluxwast.exe) ([`src/tools/fluxwast/`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/)).
   - Archived obsolete legacy Wasm examples and intrinsics into `Deprecated/`.

2. **100% Official W3C WebAssembly Test Suite Certification (`00_compliance_wast.py`)**:
   - Full validation of official W3C specifications in `vendor/wa-1.0/test/`, `vendor/wa-2.0/test/`, and `vendor/wa-3.0/test/` via `fluxwast.exe`:
     - **WA-1.0**: `73/73` files (**`19,270 / 19,270`** assertions) — **100.00%**
     - **WA-2.0**: `148/148` files (**`54,006 / 54,006`** assertions) — **100.00%**
     - **WA-3.0**: `265/265` files (**`65,323 / 65,323`** assertions) — **100.00%**
   - Raised the per-subprocess memory ceiling in [`examples/00_compliance_wast.py`](file:///D:/Projetos/TheFlux/examples/00_compliance_wast.py) to `4096 MB` (`4.0 GiB`) for stable execution of memory-intensive `memory64` tests (`memory_copy64`, `memory_fill64`, `memory_grow64`).

3. **100% Multi-Suite & Cross-Toolchain External Validation (`01_compliance_all.py` & `02_compliance_wasmer.py`)**:
   - **All 2,325 programs** across **CA (`379/379`)**, **NR (`205/205`)**, and **SA (`1,741/1,741`)** — including the resolution of [`ExampleOfFundamentosOrdenacaoBurst.flux`](file:///D:/Projetos/TheFlux/examples/ScientificAlgorithms/01_foundations/ExampleOfFundamentosOrdenacaoBurst.flux) — reached **100.00%** across all 10 internal sub-checks (`in`, `vm+vmr`, `llvm`, `wat/was 1.0`, `2.0`, `3.0`).
   - Cross-validation in [`examples/02_compliance_wasmer.py`](file:///D:/Projetos/TheFlux/examples/02_compliance_wasmer.py) against `wasmer`, `node`, `WABT 1.0/2.0` (`wat2wasm` + `wasm-validate`), and `wasm-tools 3.0`, with an explicit architectural caveat for the 41 native-host modules (`HOST_ABI_UNSUPPORTED` / `"flux_host"."call"`, certified via `01_compliance_all.py`).

4. **3-Space Indentation, Line Continuation & `web_wasm` Playground**:
   - Migrated canonical indentation to **3 spaces** across the compiler, formatter (`fluxfmt`), linter (`fluxlinter`), LSP (`fluxlsp`), and all example suites.
   - Implemented full **logical line continuation** in [`LexerCore.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/lexer/LexerCore.fdsl) and [`ParseExprs.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/parser/ParseExprs.fdsl) (preserving `NEWLINE` field separators inside `struct` and `match` `(...)` blocks while skipping `NEWLINE` before `)`/`]`), covered by [`ExampleOfLineContinuationDelimiters.flux`](file:///D:/Projetos/TheFlux/examples/Canon/ExampleOfLineContinuationDelimiters.flux) and [`ExampleOfLineContinuationOperators.flux`](file:///D:/Projetos/TheFlux/examples/Canon/ExampleOfLineContinuationOperators.flux).
   - Integrated the [`web_wasm/`](file:///D:/Projetos/TheFlux/web_wasm/index.html) playground with the 100% self-hosted compiler, virtual WASI filesystem ([`wasi_runtime.js`](file:///D:/Projetos/TheFlux/web_wasm/wasi_runtime.js), [`wasi_worker.js`](file:///D:/Projetos/TheFlux/web_wasm/wasi_worker.js)), and `t_was` / folder selection support.

---

## 🚀 2. Technical Details of Improvements

### 2.1 WebAssembly 1.0 / 2.0 / 3.0 Infrastructure & Tooling

- **Modular Backends (`was-1.0`, `was-2.0`, `was-3.0`)**:
  - Clean per-spec separation with dedicated ASTs, WAT/binary codecs, static validators, and internal VMs (`Was1Vm`, `Was2Vm`, `Was3Vm`), alongside [`WasHostBridge.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/was/WasHostBridge.fdsl) and shared helpers (`WasSharedCompress`, `WasSharedDsl`, `WasSharedHelpers`, `WasSharedStdlib`).
  - `was-3.0` supports **WasmGC** (`struct.new`, `Was3GcHeap.fdsl`), **Tail Calls** (`return_call`), **Exception Handling** (`try_table` + `throw 0` for `emit(fail, ...)`), **Memory64**, and **Relaxed SIMD**.
- **Dedicated Wasm Toolchain**:
  - `bin/fluxwas.exe` unifies execution and WAT/WASM conversion across all 3 versions.
  - `bin/fluxwast.exe` executes official W3C `.wast` scripts with `--machine` output for automated compliance auditing.

### 2.2 Lexical & Syntactic Rules (Indentation & Line Continuation)

- **Canonical 3-Space Indentation**: Standardized indentation tracking in [`src/CompilerLib/lexer/IndentTracker.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/lexer/IndentTracker.fdsl), [`fluxfmt.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxfmt/fluxfmt.flux), [`fluxlinter.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxlinter/fluxlinter.flux), [`fluxlsp.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxlsp/fluxlsp.flux), and the `Canon`, `NumericalRecipes`, and `ScientificAlgorithms` suites.
- **Line Continuation Across Operators & Delimiters**:
  - [`LexerCore.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/lexer/LexerCore.fdsl): `lexerIsLineContinuationOp` now includes `(`, `[`, and `,` alongside infix, compound assignment, dataflow (`-->`, `==>`), and member/range (`.`, `::`, `..`, `in`) operators, removing blind `pb_depth > 0` suppression so comma-less `struct` and `match` fields inside `(...)` retain `NEWLINE` boundaries.
  - [`ParseExprs.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/parser/ParseExprs.fdsl): added `parseExprSkipNewlines` before `)` in grouping/cast expressions and before `]` / `,` / `..` in indexing and slicing.

### 2.3 C Runtime, `web_wasm` Playground & Version `1.1.0`

- **Modular C Runtime**: Refinements across [`runtime/src/collections/list.c`](file:///D:/Projetos/TheFlux/runtime/src/collections/list.c), [`map.c`](file:///D:/Projetos/TheFlux/runtime/src/collections/map.c), [`set.c`](file:///D:/Projetos/TheFlux/runtime/src/collections/set.c), [`core/value.c`](file:///D:/Projetos/TheFlux/runtime/src/core/value.c), [`io/file.c`](file:///D:/Projetos/TheFlux/runtime/src/io/file.c), [`memory/arena.c`](file:///D:/Projetos/TheFlux/runtime/src/memory/arena.c), and [`strings/string.c`](file:///D:/Projetos/TheFlux/runtime/src/strings/string.c).
- **`web_wasm` Playground**: Updated [`web_wasm/server.py`](file:///D:/Projetos/TheFlux/web_wasm/server.py), [`web_wasm/index.html`](file:///D:/Projetos/TheFlux/web_wasm/index.html), [`web_wasm/wasi_worker.js`](file:///D:/Projetos/TheFlux/web_wasm/wasi_worker.js), and added [`web_wasm/wasi_runtime.js`](file:///D:/Projetos/TheFlux/web_wasm/wasi_runtime.js) with a virtual WASI filesystem and folder/file selection.
- **Version Synchronization (`1.1.0`)**: Updated [`src/version.md`](file:///D:/Projetos/TheFlux/src/version.md), [`src/main.flux`](file:///D:/Projetos/TheFlux/src/main.flux), backends (`InterpBackend`, `StdLibBridge`, `WasSharedStdlib`), CLI tools (`fluxbuilder`, `fluxfmt`, `fluxlinter`, `fluxlsp`, `fluxvm`, `fluxwas`), and the C runtime (`flux_input.c`, `fvm_main.c`, `std_runtime.c`).

---

## 📊 3. Consolidated Compliance Matrix (v1.1.0)

### 3.1 Full Internal Suite (`01_compliance_all.py`)

| Suite | Official Baseline | `in` | `vm+vmr` | `llvm` | `wat/was 1.0` | `wat/was 2.0` | `wat/was 3.0` | `result` |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **CA — Canon** | [`compliance_ALL_CA00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_ALL_CA00.md) | 379/379 | 379/379 | 379/379 | 379/379 | 379/379 | 379/379 | **100.00%** ✅ |
| **NR — Numerical Recipes** | [`compliance_ALL_NR00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_ALL_NR00.md) | 205/205 | 205/205 | 205/205 | 205/205 | 205/205 | 205/205 | **100.00%** ✅ |
| **SA — Scientific Algorithms** | [`compliance_ALL_SA00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_ALL_SA00.md) | 1741/1741 | 1741/1741 | 1741/1741 | 1741/1741 | 1741/1741 | 1741/1741 | **100.00%** ✅ |
| **Consolidated** | **CA + NR + SA** | **2325/2325** | **2325/2325** | **2325/2325** | **2325/2325** | **2325/2325** | **2325/2325** | **100.00%** ✅ |

### 3.2 Official W3C WebAssembly Suite (`00_compliance_wast.py` — [`compliance_WAST_ALL00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_WAST_ALL00.md))

| W3C Spec | `.wast` Files | `mod+rt` | `mal` | `inv` | `lnk` | `exec` | W3C Assertions (`asserts`) | Status |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **WA-1.0** | 73/73 | 100% | 100% | 100% | 100% | 100% | **19,270 / 19,270** | **100.00%** ✅ |
| **WA-2.0** | 148/148 | 100% | 100% | 100% | 100% | 100% | **54,006 / 54,006** | **100.00%** ✅ |
| **WA-3.0** | 265/265 | 100% | 100% | 100% | 100% | 100% | **65,323 / 65,323** | **100.00%** ✅ |
| **W3C Consolidated** | **486/486** | **100%** | **100%** | **100%** | **100%** | **100%** | **138,599 / 138,599** | **100.00%** ✅ |

### 3.3 External Validation (`02_compliance_wasmer.py`)

| Suite | Official Baseline | `IN` | `Internal VM (1/2/3)` | `WABT 1.0/2.0` | `wasm-tools 3.0` | `wasmer + node` (Pure WASI) |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: |
| **CA — Canon** | [`compliance_WASMER_CA00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_WASMER_CA00.md) | 379/379 ✅ | 379/379 ✅ | 379/379 ✅ | 379/379 ✅ | **338/338** ✅ *(41 `HOST_ABI_UNSUPPORTED` via `fluxwas`)* |
| **NR — Numerical Recipes** | [`compliance_WASMER_NR00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_WASMER_NR00.md) | 205/205 ✅ | 205/205 ✅ | 205/205 ✅ | 205/205 ✅ | **205/205** ✅ |
| **SA — Scientific Algorithms** | [`compliance_WASMER_SA00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_WASMER_SA00.md) | 1741/1741 ✅ | 1741/1741 ✅ | 1741/1741 ✅ | 1741/1741 ✅ | **1741/1741** ✅ |

---

## 📋 4. Next Steps / Future Roadmap ([`docs/TODO.md`](file:///D:/Projetos/TheFlux/docs/TODO.md))

- **Processor & ISA Extension Detection**: Automatic compile-time and runtime CPU capability detection (CPUID / runtime dispatch for x86-64 extensions such as SSE4.2, AVX2, AVX-512, FMA, and ARM64 NEON/SVE) to accelerate numerical, vector, matrix, and C runtime workloads.
- **Optimization Flags**: Explicit CLI optimization and target flags (`-O0`, `-O1`, `-O2`, `-O3`, `--march`, `--mtune`, etc.) wired into the LLVM backend, IR optimization passes, and `clang` invocation (currently fixed at `-O2`).
- **Compiler Tools Optimization**: Rebuilding and optimizing the entire native tool suite (`fluxc`, `fluxvm`, `fluxwas`, `fluxwast`, `fluxbuilder`, `fluxfmt`, `fluxlinter`, `fluxlsp`) leveraging the new optimization flags and ISA detection.
- **Advanced WebAssembly 3.0**: Native **Multi-Value** returns (eliminating struct outcome packing), `return_call_indirect` support, and potential **WASI 0.2 / Component Model** adoption.
- **P0 / Phase 2 Optimizations**: ASCII lookup table in the lexer, linear IR streaming/join in the LLVM backend, compact `.fbc` binary bytecode for `fluxvm`, and per-translation-unit Arena / SSO + ref-counting memory management in the C runtime.

---

*TheFlux Core Engineering Team — December 2026.*
