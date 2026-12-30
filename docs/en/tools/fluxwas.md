# 🕸️ `fluxwas` — fluxwas — Unified W3C WebAssembly 1.0 / 2.0 / 3.0 Toolchain

> **Canonical Binary**: `bin/fluxwas.exe (Windows) / bin/fluxwas (Linux)`  
> **Source Code**: [`src/tools/fluxwas/FluxWasTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/FluxWasTool.fdsl)  
> **Official Version**: `v1.2.0`  
> **Status**: ✅ Certified across TheFlux v1.2.0 ecosystem

---

## 1. Overview and Capabilities

**`fluxwas`** is TheFlux's unified CLI toolchain for **W3C WebAssembly 1.0, 2.0, and 3.0**, written purely in TheFlux ([`fluxwas.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/fluxwas.flux) + [`FluxWasTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/FluxWasTool.fdsl)). It exposes the internal `CompilerLib` WebAssembly compilers, WAT↔WASM codecs, spec validators, and native execution engines (`Was1Vm`, `Was2Vm`, `Was3Vm`).

It provides 7 subcommands to compile `.flux`/`.fdsl`, validate `.wasm`/`.wat`, execute modules locally, assemble/disassemble `.wat`↔`.wasm`, inspect custom sections/capabilities, and verify full execution roundtrips without external dependencies.

---

## 2. Operational Modes & Architecture

### 2.1 The 7 Official Subcommands
| Subcommand | Accepted Input | Purpose |
|---|---|---|
| `compile` | `.flux` / `.fdsl` | Compiles to `.wasm` and/or `.wat` identically to `fluxc --target was-?.0` |
| `validate` | `.wasm` / `.wat` / `.flux` | Runs normative W3C 1.0, 2.0, or 3.0 validation (including WA-3.0 profiles) |
| `run` | `.wasm` / `.wat` / `.flux` | Executes locally inside `Was1Vm`, `Was2Vm`, or `Was3Vm` |
| `wat2was` | `.wat` | Assembles WAT text into validated `.wasm` binary |
| `was2wat` | `.wasm` | Disassembles `.wasm` binary into canonical WAT text |
| `inspect` | `.wasm` / `.wat` / `.flux` | Inspects module sections, W3C feature sets, and custom `'name'` sections |
| `roundtrip` | `.wasm` / `.wat` / `.flux` | Executes `was → wat → was`, checking validation and runtime parity |

---

## 3. Input Specification and Command-Line Options

| Option / Flag | Argument | Default | Description |
|---|---|---|---|
| `--was-version`, `--std`, `-s` | `<1.0\|2.0\|3.0\|auto>` | `auto` | Selects target W3C WebAssembly specification |
| `--profile`, `--was-profile` | `<auto\|full\|linear\|deterministic>` | `auto` | WA-3.0 lowering/validation profile |
| `--mvp-single-result` | *none* | `false` | Enforces MVP `\|results\| <= 1` restriction (WA-1.0) |
| `--wat` | *none* | `false` | Emits `.wat` only during `compile` |
| `--emit-wat` | *none* | `false` | Emits `.wat` alongside `.wasm` during `compile` |
| `--no-wasm-names` | *none* | `false` | Omits custom `'name'` section |
| `--no-run` | *none* | `false` | Skips VM execution during `roundtrip` |
| `--stdin` | `<text>` | `""` | Passes simulated stdin during `run` / `roundtrip` |
| `-o`, `--output` | `<path>` | *auto* | Output file path or prefix |
| `-v`, `--version` | *none* | — | Prints `fluxwas version 1.2.0` |
| `-h`, `--help` | *none* | — | Prints help manual |

---

## 4. Return and Output Specifications

### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Success** | Compilation, validation, inspection, run, or roundtrip succeeded |
| `1` | **Error / Validation Failed** | Invalid version, missing input file, W3C violation, or roundtrip mismatch |

---

## 5. Canonical Usage Examples

```powershell
fluxwas compile -s 3.0 --emit-wat examples\Canon\ExampleOfArithmetic.flux -o build\arith
fluxwas validate -s 3.0 build\arith.wasm
fluxwas run -s 3.0 build\arith.wasm
fluxwas was2wat build\arith.wasm -o build\arith_dis.wat
fluxwas roundtrip -s 2.0 build\arith.wasm
```
