# 🛠️ `fluxbuilder` — fluxbuilder — Project Scaffolding, Hardware Probe, Polyglot Probe & Diagnostics

> **Canonical Binary**: `bin/fluxbuilder.exe (Windows) / bin/fluxbuilder (Linux)`  
> **Source Code**: [`src/tools/fluxbuilder/fluxbuilder.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxbuilder/fluxbuilder.flux)  
> **Official Version**: `v1.2.0`  
> **Status**: ✅ Certified across TheFlux v1.2.0 ecosystem

---

## 1. Overview and Capabilities

**`fluxbuilder`** is the native project lifecycle and environment utility for TheFlux. It combines an interactive terminal setup wizard, a non-interactive CLI mode for CI/CD pipelines, **Idempotent Repair** (`--repair`), **System Diagnostics** (`--doctor`), **Live Hardware Inventory** (`-H` / `--hw`) powered by `OsHardware`, and **Native Polyglot Toolchain Probing** (`--polyglot-probe`).

During project initialization and diagnostics, `fluxbuilder` inspects the host CPU/ISA to suggest optimization profiles (`--opt-profile portable|native`), verifies the Rust runtime (`lib/libfluxrt.a` and `lib/fluxrt.lib`), and probes installed external compilers (C, C++, Rust, Zig, Go, CUDA, Python, Pascal, Fortran, and ASM/NASM).

---

## 2. Operational Modes & Architecture

### 2.1 Interactive Wizard Mode
Run without options (`fluxbuilder` or `fluxbuilder <ProjectName>`), collecting project configuration interactively:
- Sanitized project name, initial semantic version (`1.0.0`), author, and contact e-mail (validated with `@`).
- Initial database backend (`PostgreSQL`, `SQLite`, `MySQL`, or `None`) and linkage mode (`Static` or `Dynamic`).
- Initial package list, license (`MIT`, `Apache-2.0`, `GPLv3`, `Proprietary`), local Git setup (`--git`), and hardware-aware optimization profile (`portable` or `native`).

### 2.2 Non-Interactive (`-n` / `-y`), Idempotent Repair (`--repair`), and Doctor (`--doctor`)
- `-n` / `--non-interactive` and `-y` / `--yes`: headless CI provisioning.
- `-r` / `--repair [dir]`: restores missing project scaffolding without overwriting user source files.
- `-c` / `--doctor`: validates `fluxc`, `clang`, `git`, Rust runtime libraries (`fluxrt`), and CLI tools.

### 2.3 Hardware Inventory (`-H` / `--hw`) and Polyglot Probe (`--polyglot-probe`)
- **`-H` / `--hw`**: prints full live hardware telemetry via `OsStdLib::hw*` (OS, CPU, ISA extensions, RAM, disks, USB devices, network adapters, and GPUs/VRAM).
- **`--polyglot-probe`**: probes native polyglot toolchains installed on the system (`C`, `C++`, `Rust`, `Zig`, `Fortran`, `Pascal`, `NASM/ASM`, `Go`, `CUDA`, `Python`), reporting exact versions or missing status (`POLY001`).

---

## 3. Input Specification and Command-Line Options

| Short Flag | Long Flag | Argument | Default | Description |
|---|---|---|---|---|
| `-r` | `--repair` | `[directory]` | `.` | Runs idempotent Repair Mode on the target directory |
| `-c` | `--doctor` | *none* | — | Executes environment health diagnostics |
| `-H` | `--hw` | *none* | — | Prints full OS, CPU, ISA, RAM, disk, and GPU/peripheral inventory |
| — | `--polyglot-probe` | *none* | — | Probes native polyglot toolchains installed on the host |
| `-n` | `--non-interactive` | *none* | `false` | Disables prompts, consuming supplied flags |
| `-y` | `--yes` | *none* | `false` | Accepts default options for all prompts |
| — | `--name` | `<name>` | `meu_app` | Project name (sanitized and slugified) |
| — | `--ver` | `<version>` | `1.0.0` | Initial semantic version |
| — | `--author` | `<author>` | `TheFlux Developer` | Author / maintainer name |
| — | `--email` | `<email>` | `developer@theflux.org` | Author contact e-mail (requires `@`) |
| — | `--db` | `<engine>` | `PostgreSQL` | Database engine (`PostgreSQL`, `SQLite`, `MySQL`, `None`) |
| — | `--link` | `<mode>` | `Static` | Linkage mode (`Static` or `Dynamic`) |
| — | `--pkgs` | `<packages>` | `IoStdLib, MathStdLib` | Comma-separated initial package list |
| — | `--license` | `<license>` | `MIT` | License template (`MIT`, `Apache-2.0`, `GPLv3`, `Proprietary`) |
| — | `--opt-profile` | `<mode>` | `portable` | Optimization profile (`portable` distribution vs `native` host tuning) |
| — | `--git` | `<true\|false>` | `true` | Initialize local Git repository |
| `-h` | `--help` | *none* | — | Displays CLI help manual |
| `-v` | `--version` | *none* | — | Prints utility version |

---

## 4. Return and Output Specifications

### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Success** | Project scaffolded/repaired or probe completed |
| `1` / `2` | **Validation or Environment Error** | Invalid e-mail in non-interactive mode (`2`) or doctor failure (`1`) |

### 4.2 Generated Filesystem Artifacts
- `project_config.yaml` / project manifest, `src/main.flux`, `tests/`, `docs/`, `.gitignore`, `README.md`, `LICENSE`.

---

## 5. Canonical Usage Examples

```powershell
fluxbuilder
fluxbuilder MyWebService
fluxbuilder --polyglot-probe
fluxbuilder --hw
fluxbuilder -n --name api_gateway --email dev@corp.com --db PostgreSQL --opt-profile native
fluxbuilder --repair .
```
