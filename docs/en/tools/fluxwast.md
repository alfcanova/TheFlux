# 🧪 `fluxwast` — fluxwast — Official Internal W3C WebAssembly .wast Test Script Runner

> **Canonical Binary**: `bin/fluxwast.exe (Windows) / bin/fluxwast (Linux)`  
> **Source Code**: [`src/tools/fluxwast/FluxWastTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/FluxWastTool.fdsl)  
> **Official Version**: `v1.2.0`  
> **Status**: ✅ Certified across TheFlux v1.2.0 ecosystem

---

## 1. Overview and Capabilities

**`fluxwast`** is TheFlux's official **100% internal** W3C WebAssembly Test Script (`.wast`) runner covering **W3C 1.0, 2.0, and 3.0** ([`fluxwast.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/fluxwast.flux), [`FluxWastTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/FluxWastTool.fdsl), and [`FluxWastEngine.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/FluxWastEngine.fdsl)).

Operating with zero external WebAssembly tools, it handles all official W3C directives (`(module)`, `(module binary ...)`, `(module quote ...)`, `register`, `spectest`, `invoke`, `get`, `assert_return`, `assert_trap`, `assert_exception`, `assert_exhaustion`, `assert_malformed`, `assert_invalid`, `assert_unlinkable`) alongside `was2wat → wat2was` roundtrip checks on valid modules.

---

## 2. Operational Modes & Architecture

### 2.1 Automatic Spec Detection (`auto`) & Output Modes
- **Auto-detection**: infers `3.0` (`assert_exception`, `tag`, `try_table`, `rec`, `struct.`, `array.`, `i31.`, `return_call`), `2.0` (`v128`, `externref`, `ref.null`, `memory.copy`, `table.get`, `trunc_sat`), or `1.0` from path or S-expression features.
- **Human Mode (Default)**: prints `[PASS]`/`[FAIL]` with counters (`mod`, `rt`, `mal`, `inv`, `lnk`, `exec`, `asserts`).
- **Machine Mode (`--machine`)**: emits structured `FLUXWAST_STAT|...` and `FLUXWAST_ERR|<cat>|<line>|<msg>` lines consumed by [`examples/00_compliance_wast.py`](file:///D:/Projetos/TheFlux/examples/00_compliance_wast.py).

---

## 3. Input Specification and Command-Line Options

| Flag | Argument | Default | Description |
|---|---|---|---|
| `-s`, `--std`, `--was-version` | `<1.0\|2.0\|3.0\|auto>` | `auto` | W3C WebAssembly version selector |
| `--no-roundtrip` | *none* | `false` | Skips `was2wat → wat2was` roundtrip checks on positive modules |
| `--max-errors` | `<N>` | `50` | Caps detailed error reporting (`0` = unlimited) |
| `--machine` | *none* | `false` | Emits structured `FLUXWAST_STAT` / `FLUXWAST_ERR` protocol lines |
| `--probe-exhaustion` | *none* | `false` | Isolated probe execution for `assert_exhaustion` directives |
| `--directive-idx` | `<idx>` | `0` | Directive index selector for isolated probing |
| `-v`, `--version` | *none* | — | Prints `fluxwast version 1.2.0` |
| `-h`, `--help` | *none* | — | Displays CLI help |

---

## 4. Return and Output Specifications

### 4.1 Exit Codes & Machine Output
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **100% Passed** | All W3C directives (`mod`, `rt`, `mal`, `inv`, `lnk`, `exec`) passed |
| `1` | **Failed** | Missing script or at least one normative directive failure |

---

## 5. Canonical Usage Examples

```powershell
fluxwast -s 1.0 vendor\wa-1.0\test\core\address.wast
fluxwast -s 2.0 vendor\wa-2.0\test\core\simd_lane.wast
fluxwast -s 3.0 --machine vendor\wa-3.0\test\core\gc\struct.wast
```
