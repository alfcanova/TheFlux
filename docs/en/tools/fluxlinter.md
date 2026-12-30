# 🛠️ `fluxlinter` — fluxlinter — Canonical Static Analysis and Linter Utility

> **Canonical Binary**: `bin/fluxlinter.exe (Windows) / bin/fluxlinter (Linux)`  
> **Source Code**: [`src/tools/fluxlinter/fluxlinter.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxlinter/fluxlinter.flux)  
> **Official Version**: `v1.2.0`  
> **Status**: ✅ Certified across TheFlux v1.2.0 ecosystem

---

## 1. Overview and Capabilities

**`fluxlinter`** is TheFlux's official static analyzer and linter. Inspired by Rust's Clippy, it inspects AST and token streams to detect bugs, suspicious patterns, style violations, and unnecessary complexity, with automated `--fix` remediation.

---

## 2. Operational Modes & Architecture

### 2.1 Categories and 11 Registered Rules
| Category | Default Severity | Rules |
|---|:---:|---|
| **`correctness`** | `deny` | `division_by_zero`, `unreachable_route_arm`, `empty_infinite_loop` |
| **`suspicious`** | `warn` | `self_assignment`, `tautological_comparison`, `missing_operation_emit` |
| **`style`** | `warn` | `redundant_mut`, `legacy_comment`, `naming_convention` |
| **`complexity`** | `warn` | `collapsible_route`, `superfluous_guard_parens` |

### 2.2 Severity Overrides
- `-W`/`--warn`, `-D`/`--deny`, `-A`/`--allow`, `-F`/`--forbid` accept a lint name (`fluxlinter::...`) or category name.

---

## 3. Input Specification and Command-Line Options

| Short Flag | Long Flag | Argument | Default | Description |
|---|---|---|---|---|
| `-W` | `--warn` | `<lint\|cat>` | — | Sets lint rule or category to warning |
| `-D` | `--deny` | `<lint\|cat>` | — | Elevates lint rule or category to error (exit code `1`) |
| `-A` | `--allow` | `<lint\|cat>` | — | Silences rule or category |
| `-F` | `--forbid` | `<lint\|cat>` | — | Irrevocably forbids rule or category |
| `-f` | `--fix` | *none* | `false` | Applies safe automated fixes in-place |
| `-d` | `--diff` | *none* | `false` | Prints unified diff without modifying disk |
| `-l` | `--list` | *none* | — | Lists all 11 registered lints (`--list-lints`) |
| `-e` | `--explain` | `<lint>` | — | Shows full explanation and examples for a lint |
| `-r` | `--recursive` | *none* | `false` | Traverses subdirectories recursively |
| `-h` | `--help` | *none* | — | Displays CLI help |
| `-v` | `--version` | *none* | — | Prints version (`fluxlinter version 1.2.0`) |

---

## 4. Return and Output Specifications

### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Success** | No `deny`-level violations triggered |
| `1` | **Lint Failure** | One or more `deny` violations detected |

---

## 5. Canonical Usage Examples

```powershell
fluxlinter examples\Canon\ExampleOfRoute.flux
fluxlinter -D style src\* -r
fluxlinter -d -r src\tools
fluxlinter --explain fluxlinter::redundant_mut
fluxlinter --list
```
