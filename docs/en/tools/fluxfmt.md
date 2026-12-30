# 🛠️ `fluxfmt` — fluxfmt — TheFlux Canonical Code Formatter

> **Canonical Binary**: `bin/fluxfmt.exe (Windows) / bin/fluxfmt (Linux)`  
> **Source Code**: [`src/tools/fluxfmt/fluxfmt.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxfmt/fluxfmt.flux)  
> **Official Version**: `v1.2.0`  
> **Status**: ✅ Certified across TheFlux v1.2.0 ecosystem

---

## 1. Overview and Capabilities

**`fluxfmt`** is the official canonical code formatter for TheFlux `.flux` and `.fdsl` source files.

It enforces v1.2.0 formatting rules:
1. **Strict 3-Space Indentation**: Every block nesting level uses exactly **3 spaces** (`depth * 3`), strictly forbidding raw tab characters (`\t`).
2. **Comment Normalization**: Normalizes standalone `#` comments into `#L`, preserving `#B ... B#` block comments and `#D ... D#` docstrings.
3. **Guard Simplification (`--simplify`)**: Removes redundant parentheses in `route` guards (e.g., `(x > 0) ==>` → `x > 0 ==>`).
4. **Whitespace Hygiene**: Strips trailing whitespace and normalizes line endings deterministically.

---

## 2. Operational Modes & Architecture

### 2.1 Operational Modes
- **List (`-l` / `--list`)**: Lists file paths deviating from canonical formatting (exit code `1` on mismatch).
- **Diff (`-d` / `--diff`)**: Prints standard unified diff patches without modifying disk files.
- **Write (`-w` / `--write`)**: Overwrites files in-place only when formatting changes.
- **Simplify (`-s` / `--simplify`)**: Applies guard parentheses simplification and comment cleanup.

---

## 3. Input Specification and Command-Line Options

| Short Flag | Long Flag | Argument | Default | Description |
|---|---|---|---|---|
| `-w` | `--write` | *none* | `false` | Writes formatted source in-place when modified |
| `-d` | `--diff` | *none* | `false` | Displays unified diff without altering disk files |
| `-l` | `--list` | *none* | `false` | Lists non-conforming files |
| `-s` | `--simplify` | *none* | `false` | Simplifies `#` → `#L` and superfluous route parentheses |
| `-e` | `--all-errors` | *none* | `false` | Emits all lexical/structural errors without early abort |
| `-r` | `--recursive` | *none* | `false` | Recursively traverses subdirectories |
| `-h` | `--help` | *none* | — | Displays CLI help |
| `-v` | `--version` | *none* | — | Prints version (`fluxfmt version 1.2.0`) |

---

## 4. Return and Output Specifications

### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Compliant / Success** | Clean formatting or in-place write succeeded |
| `1` | **Deviation or Error** | Non-conforming files under `-l`, or lexical/structural error |

---

## 5. Canonical Usage Examples

```powershell
fluxfmt -l -r src\*
fluxfmt -d examples\Canon\ExampleOfRoute.flux
fluxfmt -s -w src\tools\fluxfmt\fluxfmt.flux
```
