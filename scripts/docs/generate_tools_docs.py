#!/usr/bin/env python3
"""Gerador e Sincronizador de Documentação Técnica Bilíngue das Ferramentas Canônicas e FVM v2 (v1.2.0).

Gera documentação técnica oficial, detalhada e bilíngue em docs/pt_BR/tools/ e docs/en/tools/ para:
  - fluxbuilder (Scaffolding, Wizard, Reparo, Doctor, -H/--hw, --polyglot-probe, --opt-profile)
  - fluxfmt (Formatador Canônico de 3 espaços, Simplificação e Diffs)
  - fluxlinter (Linter Estático estilo Clippy, 11 Lints, Severidades e Autofix)
  - fluxlsp (Servidor LSP JSON-RPC 2.0 e Exportador XML UDL 2.1)
  - fluxvm (Motor Fast Virtual Machine v2 100% Rust: IPC Named Pipe/Unix Socket, Serviço SCM/systemd)
  - FvmBytecode (Especificação binária FLXB v2, 68 opcodes FvmOpV2 e FvmVal 16-byte)
  - FvmClient (Conector FDSL FvmContract / FvmClient em src/tools/fluxvm/)
  - fluxwas (Toolchain W3C WebAssembly 1.0 / 2.0 / 3.0 Unificada)
  - fluxwast (Runner Oficial Interno W3C .wast 1.0 / 2.0 / 3.0)

Uso:
  python scripts/docs/generate_tools_docs.py
  python scripts/docs/generate_tools_docs.py --verify
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8")

REPO_ROOT = Path(__file__).resolve().parent.parent.parent
DOCS_PT_DIR = REPO_ROOT / "docs" / "pt_BR" / "tools"
DOCS_EN_DIR = REPO_ROOT / "docs" / "en" / "tools"

TOOLS_METADATA = {
    "fluxbuilder": {
        "title_pt": "fluxbuilder — Utilitário de Scaffolding, Hardware Probe, Sonda Poliglota e Diagnóstico",
        "title_en": "fluxbuilder — Project Scaffolding, Hardware Probe, Polyglot Probe & Diagnostics",
        "binary": "bin/fluxbuilder.exe (Windows) / bin/fluxbuilder (Linux)",
        "source": "src/tools/fluxbuilder/fluxbuilder.flux",
        "version": "1.2.0",
        "icon": "🛠️",
        "desc_pt": """O **`fluxbuilder`** é o utilitário nativo de gerenciamento do ciclo inicial de projetos TheFlux. Oferece um assistente interativo (*Wizard*), modo não-interativo para CI/CD, **Reparo Idempotente** (`--repair`), **Diagnóstico de Ambiente** (`--doctor`), **Inventário Nativo de Hardware** (`-H` / `--hw`) integrado à `OsHardware` e **Sonda de Toolchains Poliglotas** (`--polyglot-probe`).

Ao inicializar ou reparar projetos, o `fluxbuilder` detecta automaticamente a CPU/ISA do host para recomendar perfis de otimização (`--opt-profile portable|native`), verifica o runtime Rust (`lib/libfluxrt.a` e `lib/fluxrt.lib`) e valida os compiladores externos instalados no sistema (C, C++, Rust, Zig, Go, CUDA, Python, Pascal, Fortran e ASM/NASM).""",
        "desc_en": """**`fluxbuilder`** is the native project lifecycle and environment utility for TheFlux. It combines an interactive terminal setup wizard, a non-interactive CLI mode for CI/CD pipelines, **Idempotent Repair** (`--repair`), **System Diagnostics** (`--doctor`), **Live Hardware Inventory** (`-H` / `--hw`) powered by `OsHardware`, and **Native Polyglot Toolchain Probing** (`--polyglot-probe`).

During project initialization and diagnostics, `fluxbuilder` inspects the host CPU/ISA to suggest optimization profiles (`--opt-profile portable|native`), verifies the Rust runtime (`lib/libfluxrt.a` and `lib/fluxrt.lib`), and probes installed external compilers (C, C++, Rust, Zig, Go, CUDA, Python, Pascal, Fortran, and ASM/NASM).""",
        "modes_pt": """### 2.1 Assistente Interativo (Modo Wizard)
Executado sem opções (`fluxbuilder` ou `fluxbuilder <NomeDoProjeto>`), o utilitário coleta interativamente:
- Nome sanitizado do projeto, versão inicial (padrão `1.0.0`), autor e e-mail (validado com `@`).
- Banco de dados (`PostgreSQL`, `SQLite`, `MySQL` ou `None`) e modo de linkagem (`Static` ou `Dynamic`).
- Dependências iniciais, licença (`MIT`, `Apache-2.0`, `GPLv3`, `Proprietary`), repositório Git (`--git`) e perfil de otimização de CPU (`portable` ou `native`).

### 2.2 Modo Não-Interativo (`-n` / `-y`), Reparo (`--repair`) e Doctor (`--doctor`)
- `-n` / `--non-interactive` e `-y` / `--yes`: provisionamento determinístico sem prompts.
- `-r` / `--repair [dir]`: restaura estrutura mínima (`project_config.yaml`, `src/`, `tests/`, `docs/`) sem sobrescrever código existente.
- `-c` / `--doctor`: valida `fluxc`, `clang`, `git`, runtime Rust (`fluxrt`) e ferramentas auxiliares.

### 2.3 Inventário de Hardware (`-H` / `--hw`) e Sonda Poliglota (`--polyglot-probe`)
- **`-H` / `--hw`**: exibe inventário completo obtido via `OsStdLib::hw*` (SO, CPU, ISA SIMD/AVX/NEON/RVV, RAM, discos, dispositivos USB, rede e GPUs/VRAM).
- **`--polyglot-probe`**: testa todas as toolchains nativas suportadas pelo compilador poliglota (`C`, `C++`, `Rust`, `Zig`, `Fortran`, `Pascal`, `NASM/ASM`, `Go`, `CUDA`, `Python`) exibindo versão detectada ou estado `[AUSENTE]` (`POLY001`).""",
        "modes_en": """### 2.1 Interactive Wizard Mode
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
- **`--polyglot-probe`**: probes native polyglot toolchains installed on the system (`C`, `C++`, `Rust`, `Zig`, `Fortran`, `Pascal`, `NASM/ASM`, `Go`, `CUDA`, `Python`), reporting exact versions or missing status (`POLY001`).""",
        "inputs_table_pt": r"""| Flag Curta | Flag Longa | Argumento | Padrão | Descrição |
|---|---|---|---|---|
| `-r` | `--repair` | `[diretório]` | `.` | Executa o Modo Reparo idempotente no diretório alvo |
| `-c` | `--doctor` | *nenhum* | — | Executa diagnóstico do ambiente (compilador, LLVM/Clang, Git, runtime) |
| `-H` | `--hw` | *nenhum* | — | Exibe inventário completo de SO, CPU, ISA, RAM, Discos e Periféricos |
| — | `--polyglot-probe` | *nenhum* | — | Sonda toolchains nativas poliglotas disponíveis no sistema |
| `-n` | `--non-interactive` | *nenhum* | `false` | Desativa perguntas interativas usando parâmetros passados |
| `-y` | `--yes` | *nenhum* | `false` | Assume respostas padrão para todas as perguntas |
| — | `--name` | `<nome>` | `meu_app` | Nome do projeto (sanitizado e slugificado) |
| — | `--ver` | `<versao>` | `1.0.0` | Versão inicial do projeto |
| — | `--author` | `<autor>` | `TheFlux Developer` | Nome do autor / desenvolvedor |
| — | `--email` | `<email>` | `developer@theflux.org` | E-mail de contato (exige `@`) |
| — | `--db` | `<engine>` | `PostgreSQL` | Banco de dados (`PostgreSQL`, `SQLite`, `MySQL`, `None`) |
| — | `--link` | `<modo>` | `Static` | Modo de linkagem (`Static` ou `Dynamic`) |
| — | `--pkgs` | `<pacotes>` | `IoStdLib, MathStdLib` | Pacotes iniciais separados por vírgula |
| — | `--license` | `<licenca>` | `MIT` | Licença (`MIT`, `Apache-2.0`, `GPLv3`, `Proprietary`) |
| — | `--opt-profile` | `<modo>` | `portable` | Perfil de otimização (`portable` para distribuição ou `native` local) |
| — | `--git` | `<true\|false>` | `true` | Inicializar repositório Git local |
| `-h` | `--help` | *nenhum* | — | Exibe este manual de ajuda |
| `-v` | `--version` | *nenhum* | — | Exibe a versão oficial do utilitário |""",
        "inputs_table_en": r"""| Short Flag | Long Flag | Argument | Default | Description |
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
| `-v` | `--version` | *none* | — | Prints utility version |""",
        "outputs_pt": """### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Sucesso** | Projeto criado/reparado ou sonda executada com sucesso |
| `1` / `2` | **Erro de Validação ou Ambiente** | E-mail inválido no modo não-interativo (`2`) ou falha de ambiente no doctor (`1`) |

### 4.2 Artefatos Gerados
- `project_config.yaml` / manifestos do projeto, `src/main.flux`, `tests/`, `docs/`, `.gitignore`, `README.md`, `LICENSE`.""",
        "outputs_en": """### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Success** | Project scaffolded/repaired or probe completed |
| `1` / `2` | **Validation or Environment Error** | Invalid e-mail in non-interactive mode (`2`) or doctor failure (`1`) |

### 4.2 Generated Filesystem Artifacts
- `project_config.yaml` / project manifest, `src/main.flux`, `tests/`, `docs/`, `.gitignore`, `README.md`, `LICENSE`.""",
        "examples_pt": """```powershell
fluxbuilder
fluxbuilder MeuServicoWeb
fluxbuilder --polyglot-probe
fluxbuilder --hw
fluxbuilder -n --name api_gateway --email dev@empresa.com --db PostgreSQL --opt-profile native
fluxbuilder --repair .
```""",
        "examples_en": """```powershell
fluxbuilder
fluxbuilder MyWebService
fluxbuilder --polyglot-probe
fluxbuilder --hw
fluxbuilder -n --name api_gateway --email dev@corp.com --db PostgreSQL --opt-profile native
fluxbuilder --repair .
```""",
    },

    "fluxfmt": {
        "title_pt": "fluxfmt — Utilitário de Formatação Canônica de Código TheFlux",
        "title_en": "fluxfmt — TheFlux Canonical Code Formatter",
        "binary": "bin/fluxfmt.exe (Windows) / bin/fluxfmt (Linux)",
        "source": "src/tools/fluxfmt/fluxfmt.flux",
        "version": "1.2.0",
        "icon": "🛠️",
        "desc_pt": """O **`fluxfmt`** é o formatador oficial de código-fonte da linguagem TheFlux, garantindo formatação determinística em arquivos `.flux` e `.fdsl`.

Ele impõe as regras canônicas da versão `1.2.0`:
1. **Indentação Estrita de 3 Espaços**: Cada nível de bloco recebe exatamente **3 espaços** (`depth * 3`), com proibição estrita de tabulações (`\\t`).
2. **Normalização de Comentários**: Converte `#` isolados em `#L` preservando blocos `#B ... B#` e docstrings `#D ... D#`.
3. **Simplificação de Guardas (`--simplify`)**: Remove parênteses supérfluos em cláusulas `route` (ex.: `(x > 0) ==>` → `x > 0 ==>`).
4. **Higiene de Fim de Linha e Espaços**: Remove trailing whitespace e normaliza quebras de linha.""",
        "desc_en": """**`fluxfmt`** is the official canonical code formatter for TheFlux `.flux` and `.fdsl` source files.

It enforces v1.2.0 formatting rules:
1. **Strict 3-Space Indentation**: Every block nesting level uses exactly **3 spaces** (`depth * 3`), strictly forbidding raw tab characters (`\\t`).
2. **Comment Normalization**: Normalizes standalone `#` comments into `#L`, preserving `#B ... B#` block comments and `#D ... D#` docstrings.
3. **Guard Simplification (`--simplify`)**: Removes redundant parentheses in `route` guards (e.g., `(x > 0) ==>` → `x > 0 ==>`).
4. **Whitespace Hygiene**: Strips trailing whitespace and normalizes line endings deterministically.""",
        "modes_pt": """### 2.1 Modos de Operação
- **Verificação (`-l` / `--list`)**: Lista caminhos fora do padrão canônico (retorna exit code `1` se houver divergências).
- **Diff (`-d` / `--diff`)**: Imprime diff unificado (`---` / `+++` / `@@`) sem gravar em disco.
- **Escrita (`-w` / `--write`)**: Reescreve apenas os arquivos modificados.
- **Simplificação (`-s` / `--simplify`)**: Simplifica parênteses redundantes e comentários legados.""",
        "modes_en": """### 2.1 Operational Modes
- **List (`-l` / `--list`)**: Lists file paths deviating from canonical formatting (exit code `1` on mismatch).
- **Diff (`-d` / `--diff`)**: Prints standard unified diff patches without modifying disk files.
- **Write (`-w` / `--write`)**: Overwrites files in-place only when formatting changes.
- **Simplify (`-s` / `--simplify`)**: Applies guard parentheses simplification and comment cleanup.""",
        "inputs_table_pt": """| Flag Curta | Flag Longa | Argumento | Padrão | Descrição |
|---|---|---|---|---|
| `-w` | `--write` | *nenhum* | `false` | Reescreve o arquivo fonte no disco se houver mudanças |
| `-d` | `--diff` | *nenhum* | `false` | Exibe diff unificado sem alterar o disco |
| `-l` | `--list` | *nenhum* | `false` | Lista arquivos fora do padrão canônico |
| `-s` | `--simplify` | *nenhum* | `false` | Simplifica `#` → `#L` e parênteses supérfluos em rotas |
| `-e` | `--all-errors` | *nenhum* | `false` | Reporta todos os erros léxicos/estruturais sem abortar cedo |
| `-r` | `--recursive` | *nenhum* | `false` | Percorre subdiretórios recursivamente |
| `-h` | `--help` | *nenhum* | — | Exibe o manual de ajuda |
| `-v` | `--version` | *nenhum* | — | Exibe a versão (`fluxfmt version 1.2.0`) |""",
        "inputs_table_en": """| Short Flag | Long Flag | Argument | Default | Description |
|---|---|---|---|---|
| `-w` | `--write` | *none* | `false` | Writes formatted source in-place when modified |
| `-d` | `--diff` | *none* | `false` | Displays unified diff without altering disk files |
| `-l` | `--list` | *none* | `false` | Lists non-conforming files |
| `-s` | `--simplify` | *none* | `false` | Simplifies `#` → `#L` and superfluous route parentheses |
| `-e` | `--all-errors` | *none* | `false` | Emits all lexical/structural errors without early abort |
| `-r` | `--recursive` | *none* | `false` | Recursively traverses subdirectories |
| `-h` | `--help` | *none* | — | Displays CLI help |
| `-v` | `--version` | *none* | — | Prints version (`fluxfmt version 1.2.0`) |""",
        "outputs_pt": """### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Conforme / Sucesso** | Código já formatado ou reescrito com sucesso |
| `1` | **Divergência ou Erro** | Arquivos fora do padrão em `-l`, ou erro estrutural/léxico |""",
        "outputs_en": """### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Compliant / Success** | Clean formatting or in-place write succeeded |
| `1` | **Deviation or Error** | Non-conforming files under `-l`, or lexical/structural error |""",
        "examples_pt": """```powershell
fluxfmt -l -r src\\*
fluxfmt -d examples\\Canon\\ExampleOfRoute.flux
fluxfmt -s -w src\\tools\\fluxfmt\\fluxfmt.flux
```""",
        "examples_en": """```powershell
fluxfmt -l -r src\\*
fluxfmt -d examples\\Canon\\ExampleOfRoute.flux
fluxfmt -s -w src\\tools\\fluxfmt\\fluxfmt.flux
```""",
    },

    "fluxlinter": {
        "title_pt": "fluxlinter — Utilitário de Análise Estática e Linter Canônico",
        "title_en": "fluxlinter — Canonical Static Analysis and Linter Utility",
        "binary": "bin/fluxlinter.exe (Windows) / bin/fluxlinter (Linux)",
        "source": "src/tools/fluxlinter/fluxlinter.flux",
        "version": "1.2.0",
        "icon": "🛠️",
        "desc_pt": """O **`fluxlinter`** é o analisador estático e linter canônico do TheFlux. Inspirado no Clippy (`rustc`), realiza inspeções estruturais e semânticas sobre AST e tokens para identificar bugs lógicos, padrões suspeitos, desvios de estilo e complexidade desnecessária, oferecendo correção automática (`--fix`).""",
        "desc_en": """**`fluxlinter`** is TheFlux's official static analyzer and linter. Inspired by Rust's Clippy, it inspects AST and token streams to detect bugs, suspicious patterns, style violations, and unnecessary complexity, with automated `--fix` remediation.""",
        "modes_pt": """### 2.1 Categorias e 11 Regras Registradas
| Categoria | Nível Padrão | Regras |
|---|:---:|---|
| **`correctness`** | `deny` | `division_by_zero`, `unreachable_route_arm`, `empty_infinite_loop` |
| **`suspicious`** | `warn` | `self_assignment`, `tautological_comparison`, `missing_operation_emit` |
| **`style`** | `warn` | `redundant_mut`, `legacy_comment`, `naming_convention` |
| **`complexity`** | `warn` | `collapsible_route`, `superfluous_guard_parens` |

### 2.2 Controle de Severidade
- `-W`/`--warn`, `-D`/`--deny`, `-A`/`--allow`, `-F`/`--forbid` aceitam `<lint>` qualificado (`fluxlinter::...`) ou `<categoria>`.""",
        "modes_en": """### 2.1 Categories and 11 Registered Rules
| Category | Default Severity | Rules |
|---|:---:|---|
| **`correctness`** | `deny` | `division_by_zero`, `unreachable_route_arm`, `empty_infinite_loop` |
| **`suspicious`** | `warn` | `self_assignment`, `tautological_comparison`, `missing_operation_emit` |
| **`style`** | `warn` | `redundant_mut`, `legacy_comment`, `naming_convention` |
| **`complexity`** | `warn` | `collapsible_route`, `superfluous_guard_parens` |

### 2.2 Severity Overrides
- `-W`/`--warn`, `-D`/`--deny`, `-A`/`--allow`, `-F`/`--forbid` accept a lint name (`fluxlinter::...`) or category name.""",
        "inputs_table_pt": r"""| Flag Curta | Flag Longa | Argumento | Padrão | Descrição |
|---|---|---|---|---|
| `-W` | `--warn` | `<lint\|cat>` | — | Trata lint ou categoria como warning |
| `-D` | `--deny` | `<lint\|cat>` | — | Trata lint ou categoria como erro (exit code `1`) |
| `-A` | `--allow` | `<lint\|cat>` | — | Silencia o lint ou categoria |
| `-F` | `--forbid` | `<lint\|cat>` | — | Proibição irrevogável do lint ou categoria |
| `-f` | `--fix` | *nenhum* | `false` | Aplica correções seguras no disco |
| `-d` | `--diff` | *nenhum* | `false` | Exibe diff proposto sem alterar o disco |
| `-l` | `--list` | *nenhum* | — | Lista todos os 11 lints registrados (`--list-lints`) |
| `-e` | `--explain` | `<lint>` | — | Explica detalhadamente e exemplifica um lint |
| `-r` | `--recursive` | *nenhum* | `false` | Percorre subdiretórios recursivamente |
| `-h` | `--help` | *nenhum* | — | Exibe o manual de ajuda |
| `-v` | `--version` | *nenhum* | — | Exibe a versão (`fluxlinter version 1.2.0`) |""",
        "inputs_table_en": r"""| Short Flag | Long Flag | Argument | Default | Description |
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
| `-v` | `--version` | *none* | — | Prints version (`fluxlinter version 1.2.0`) |""",
        "outputs_pt": """### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Sucesso** | Sem violações com nível `deny` |
| `1` | **Erro de Lint** | Uma ou mais regras `deny` disparadas |""",
        "outputs_en": """### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Success** | No `deny`-level violations triggered |
| `1` | **Lint Failure** | One or more `deny` violations detected |""",
        "examples_pt": """```powershell
fluxlinter examples\\Canon\\ExampleOfRoute.flux
fluxlinter -D style src\\* -r
fluxlinter -d -r src\\tools
fluxlinter --explain fluxlinter::redundant_mut
fluxlinter --list
```""",
        "examples_en": """```powershell
fluxlinter examples\\Canon\\ExampleOfRoute.flux
fluxlinter -D style src\\* -r
fluxlinter -d -r src\\tools
fluxlinter --explain fluxlinter::redundant_mut
fluxlinter --list
```""",
    },

    "fluxlsp": {
        "title_pt": "fluxlsp — Servidor Language Server Protocol (LSP) e Exportador UDL",
        "title_en": "fluxlsp — Language Server Protocol (LSP) Server & UDL Exporter",
        "binary": "bin/fluxlsp.exe (Windows) / bin/fluxlsp (Linux)",
        "source": "src/tools/fluxlsp/fluxlsp.flux",
        "version": "1.2.0",
        "icon": "🛠️",
        "desc_pt": """O **`fluxlsp`** é o servidor de linguagem oficial da linguagem TheFlux (LSP JSON-RPC 2.0 via `stdio`) e gerador de realce sintático UDL 2.1 (`--xml`) para Notepad++.

Ele integra diagnósticos em tempo real (incluindo checagem canônica **`LSP_INDENT` em múltiplos de 3 espaços** e detecção de tabs `LSP_NO_TAB`), hover docs, autocompletar com snippets, navegação para definição, formatação (`textDocument/formatting`) e símbolos de contorno (`textDocument/documentSymbol`).""",
        "desc_en": """**`fluxlsp`** is the official TheFlux Language Server Protocol (LSP) implementation over JSON-RPC 2.0 (`stdio`) and Notepad++ UDL 2.1 syntax exporter (`--xml`).

It delivers real-time diagnostics (including canonical **3-space indentation validation `LSP_INDENT`** and tab checks `LSP_NO_TAB`), hover documentation, snippet completion, go-to-definition, document formatting, and document symbol outlines.""",
        "modes_pt": """### 2.1 Servidor LSP (`stdio` JSON-RPC 2.0)
Capacidades anunciadas em `initialize` (`serverInfo.version: "1.2.0"`):
- `textDocumentSync: 1`, `hoverProvider`, `completionProvider` (gatilhos `.`, `:`, `#`), `definitionProvider`, `documentFormattingProvider`, `documentSymbolProvider`.
- Emissão de `textDocument/publishDiagnostics` com regras canônicas de **3 espaços**.

### 2.2 Gerador XML UDL 2.1 (`--xml [caminho]`)
Exporta definição XML de palavras-chave, operadores e comentários para Notepad++ (padrão `theflux_npp.xml`).""",
        "modes_en": """### 2.1 LSP Server (`stdio` JSON-RPC 2.0)
Advertised `initialize` capabilities (`serverInfo.version: "1.2.0"`):
- `textDocumentSync: 1`, `hoverProvider`, `completionProvider` (triggers `.`, `:`, `#`), `definitionProvider`, `documentFormattingProvider`, `documentSymbolProvider`.
- Live `textDocument/publishDiagnostics` with canonical **3-space** indentation checking.

### 2.2 Notepad++ UDL 2.1 XML Generator (`--xml [path]`)
Exports Notepad++ XML syntax definition (defaults to `theflux_npp.xml`).""",
        "inputs_table_pt": """| Opção / Flag | Argumento | Padrão | Descrição |
|---|---|---|---|
| *nenhuma* | — | — | Inicia servidor LSP JSON-RPC 2.0 em `stdio` |
| `--xml` | `[caminho]` | `theflux_npp.xml` | Exporta arquivo XML UDL 2.1 para Notepad++ |
| `-h`, `--help` | *nenhum* | — | Exibe manual de ajuda |
| `-v`, `--version` | *nenhum* | — | Exibe versão (`fluxlsp version 1.2.0`) |""",
        "inputs_table_en": """| Option / Flag | Argument | Default | Description |
|---|---|---|---|
| *none* | — | — | Starts JSON-RPC 2.0 LSP server on `stdio` |
| `--xml` | `[path]` | `theflux_npp.xml` | Exports Notepad++ UDL 2.1 XML definition |
| `-h`, `--help` | *none* | — | Displays CLI help |
| `-v`, `--version` | *none* | — | Prints version (`fluxlsp version 1.2.0`) |""",
        "outputs_pt": """### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Sucesso** | Encerramento limpo do LSP (`shutdown`/`exit`) ou XML gravado |
| `1` | **Erro de I/O ou Protocolo** | Erro ao gravar XML ou quebra de pipe JSON-RPC |""",
        "outputs_en": """### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Success** | Clean LSP shutdown or XML export succeeded |
| `1` | **I/O or Protocol Error** | XML write error or broken JSON-RPC stream |""",
        "examples_pt": """```powershell
fluxlsp
fluxlsp --xml theflux_notepadpp.xml
```""",
        "examples_en": """```powershell
fluxlsp
fluxlsp --xml theflux_notepadpp.xml
```""",
    },

    "fluxvm": {
        "title_pt": "fluxvm — Máquina Virtual Rápida FVM v2 (Rust Runtime, IPC & Serviço OS)",
        "title_en": "fluxvm — Fast Virtual Machine FVM v2 (Rust Engine, IPC & OS Service)",
        "binary": "bin/fluxvm.exe (Windows) / bin/fluxvm (Linux)",
        "source": "runtime/crates/fluxvm/src/main.rs",
        "version": "1.2.0",
        "icon": "⚡",
        "desc_pt": """O **`fluxvm`** é a Máquina Virtual Rápida de **2ª Geração (FVM v2)** da linguagem TheFlux, integralmente implementada em **Rust** ([`runtime/crates/fluxvm/`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs)) sobre a biblioteca compartilhada do runtime [`libfluxrt`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/lib.rs) — complementada pelo CLI/cliente self-hosted em [`src/tools/fluxvm/`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FluxVmTool.fdsl).

Diferente do protótipo legado C v1 baseado em JSON, a **FVM v2** executa exclusivamente bytecode binário de registradores **`FLXB v2`** (`.fvmbc`), possui cache LRU em memória no daemon residente (`cache.rs`) e oferece IPC cross-platform de baixíssima latência via **Named Pipe** no Windows (`\\\\.\\pipe\\theflux_fvm` / Serviço SCM) e **Unix Domain Socket** / **`systemd`** no Linux (`/run/theflux/fvm.sock` ou `$XDG_RUNTIME_DIR/theflux_fvm.sock` / `/tmp/theflux_fvm_<uid>.sock`).""",
        "desc_en": """**`fluxvm`** is TheFlux's **2nd-Generation Fast Virtual Machine (FVM v2)**, fully implemented in **Rust** ([`runtime/crates/fluxvm/`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs)) linked against [`libfluxrt`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/lib.rs), alongside the self-hosted FDSL tool/client wrappers under [`src/tools/fluxvm/`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FluxVmTool.fdsl).

Replacing the legacy C v1 JSON VM, **FVM v2** executes register-based binary **`FLXB v2`** bytecode (`.fvmbc`), integrates an in-memory LRU module cache in daemon mode (`cache.rs`), and supports cross-platform low-latency IPC over **Windows Named Pipes** (`\\\\.\\pipe\\theflux_fvm` + Windows SCM service) and **Linux Unix Domain Sockets** / **`systemd`** (`/run/theflux/fvm.sock`, `$XDG_RUNTIME_DIR/theflux_fvm.sock`, or `/tmp/theflux_fvm_<uid>.sock`).""",
        "modes_pt": """### 2.1 Arquitetura Interna do Crate `fluxvm` (Rust)
```mermaid
flowchart TD
    CLI["CLI & Argumentos (runtime/crates/fluxvm/src/main.rs)"] --> Mode{"Modo"}
    Mode -->|Padrao com auto-deteccao| Probe["Deteccao de Servico Ativo"]
    Mode -->|--local| Loader["Loader FLXB v2 (loader.rs)"]
    Mode -->|--inject| IPC["Cliente IPC Binario FVMI v2 (service/mod.rs)"]
    Mode -->|--daemon / --service| Server["Daemon Residente Windows SCM / Linux systemd"]
    IPC <-->|Named Pipe ou Unix Socket| Server
    Server --> Cache["Cache LRU de Modulos (cache.rs)"]
    Cache --> Engine["Motor de Execucao FvmOpV2 (engine.rs)"]
    Loader --> Engine
    Engine <--> Intr["Tabela de Intrinsicos + FFI (intrinsics.rs / intrinsics_table.rs)"]
    Intr <--> FluxRt["libfluxrt (Rust Runtime ABI)"]
```

| Módulo Rust (`runtime/crates/fluxvm/src/`) | Responsabilidade |
|---|---|
| [`main.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs) | Entrypoint CLI, parsing de flags (`--local`, `--inject`, `--daemon`, `--service`, `--stats`, `--bench`), telemetria e fallback. |
| [`bytecode.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/bytecode.rs) | Definições de `FvmOpV2` (`68` opcodes), `FvmInsnV2` (`8` bytes), `FvmVal` (`16` bytes), `FvmFuncV2` e `FvmModuleV2`. |
| [`loader.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/loader.rs) | Validador e parser binário `FLXB v2` (cabeçalho de `40` bytes, string pool, constant pool `12` bytes, hash FNV-1a). |
| [`engine.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/engine.rs) | Máquina virtual de registradores com despacho otimizado dos 68 opcodes. |
| [`cache.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/cache.rs) | Cache LRU residente compartilhado via `Arc<FvmModuleV2>` com contagem de hits/misses. |
| [`intrinsics.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/intrinsics.rs) / [`intrinsics_table.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/intrinsics_table.rs) | Ponte de intrínsecos StdLib e FFI contra os símbolos exportados de `fluxrt`. |
| [`service/windows.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/service/windows.rs) / [`service/posix.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/service/posix.rs) | Protocolo IPC `FVMI v2`, SCM do Windows e unidade `theflux-fvm.service` (`systemd`) no Linux. |

### 2.2 Guias Relacionados
- Especificação binária **`FLXB v2`** e tabela dos 68 opcodes: [`FvmBytecode.md`](FvmBytecode.md)
- Conector programático FDSL (`FvmContract` / `FvmClient`): [`FvmClient.md`](FvmClient.md)""",
        "modes_en": """### 2.1 Internal Architecture of Crate `fluxvm` (Rust)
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
- Programmatic FDSL client (`FvmContract` / `FvmClient`): [`FvmClient.md`](FvmClient.md)""",
        "inputs_table_pt": r"""| Opção / Flag | Argumento | Descrição |
|---|---|---|
| `<arquivo.fvmbc>` | `[args...]` | Executa bytecode `FLXB v2` (auto-detecta serviço ativo; fallback local) |
| `--local` | `<arquivo.fvmbc> [args]` | Força execução standalone local sem usar IPC |
| `--inject` | `<arquivo.fvmbc> [args]` | Injeta execução via protocolo IPC no daemon/serviço ativo |
| `--daemon` | `[--user]` | Executa o servidor IPC residente em console (sem instalação OS) |
| `--service` | `<install\|uninstall\|start\|stop\|status\|run> [--user]` | Gerencia serviço nativo (Windows SCM / Linux `systemd`) |
| `--status` / `--ping` | *nenhum* | Verifica atividade do serviço residente e mede RTT IPC em microssegundos |
| `--stats` | *nenhum* | Exibe telemetria ao vivo (uptime, requisições, workers e taxa do cache LRU) |
| `--cache-clear` | *nenhum* | Limpa o cache LRU de módulos carregados no daemon |
| `--stop` | *nenhum* | Envia sinal de encerramento gracioso ao serviço/daemon ativo |
| `--bench` | `<arquivo.fvmbc> [-n N]` | Executa benchmark de `N` iterações (padrão `100`) com Cold, Min/Avg, p50/p99 e execs/s |
| `--stdin` | `<texto>` | Passa string explícita como entrada padrão ao programa |
| `-v`, `--version` | *nenhum* | Exibe `TheFlux FVM v2 (fluxvm) 1.2.0 [FLXB v2]` |
| `-h`, `--help` | *nenhum* | Exibe uso e flags |""",
        "inputs_table_en": r"""| Option / Flag | Argument | Description |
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
| `-h`, `--help` | *none* | Prints usage and options |""",
        "outputs_pt": """### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Sucesso** | Execução do bytecode concluída com `exit_code == 0` ou comando de serviço atendido |
| `1` | **Erro / Serviço Inativo** | Bytecode inválido/inexistente, `--status`/`--stats`/`--inject` sem daemon ativo |""",
        "outputs_en": """### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Success** | Bytecode exited `0` or service control command succeeded |
| `1` | **Error / Inactive Service** | Invalid/missing `.fvmbc`, or `--status`/`--stats`/`--inject` with no running service |""",
        "examples_pt": """```powershell
fluxc --target vm -o build\\app examples\\Canon\\ExampleOfArithmetic.flux
fluxvm --local build\\app.fvmbc
fluxvm --daemon
fluxvm --ping
fluxvm --bench build\\app.fvmbc -n 500
```""",
        "examples_en": """```powershell
fluxc --target vm -o build\\app examples\\Canon\\ExampleOfArithmetic.flux
fluxvm --local build\\app.fvmbc
fluxvm --daemon
fluxvm --ping
fluxvm --bench build\\app.fvmbc -n 500
```""",
    },

    "fluxwas": {
        "title_pt": "fluxwas — Toolchain WebAssembly Unificada (W3C 1.0 / 2.0 / 3.0)",
        "title_en": "fluxwas — Unified W3C WebAssembly 1.0 / 2.0 / 3.0 Toolchain",
        "binary": "bin/fluxwas.exe (Windows) / bin/fluxwas (Linux)",
        "source": "src/tools/fluxwas/FluxWasTool.fdsl",
        "version": "1.2.0",
        "icon": "🕸️",
        "desc_pt": """O **`fluxwas`** é a toolchain unificada de linha de comando para **WebAssembly 1.0, 2.0 e 3.0** escrita 100% em TheFlux ([`fluxwas.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/fluxwas.flux) + [`FluxWasTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/FluxWasTool.fdsl)), integrando diretamente os compiladores, montadores/desmontadores WAT↔WASM, validadores estruturais/normativos e VMs nativas (`Was1Vm`, `Was2Vm`, `Was3Vm`) da `CompilerLib`.

Ele oferece 7 subcomandos para compilar `.flux`/`.fdsl`, validar `.wasm`/`.wat`, executar módulos WASI/host no runtime interno, desmontar/montar entre `.wat` e `.wasm`, inspecionar seções e testar roundtrips completos sem depender de ferramentas externas.""",
        "desc_en": """**`fluxwas`** is TheFlux's unified CLI toolchain for **W3C WebAssembly 1.0, 2.0, and 3.0**, written purely in TheFlux ([`fluxwas.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/fluxwas.flux) + [`FluxWasTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/FluxWasTool.fdsl)). It exposes the internal `CompilerLib` WebAssembly compilers, WAT↔WASM codecs, spec validators, and native execution engines (`Was1Vm`, `Was2Vm`, `Was3Vm`).

It provides 7 subcommands to compile `.flux`/`.fdsl`, validate `.wasm`/`.wat`, execute modules locally, assemble/disassemble `.wat`↔`.wasm`, inspect custom sections/capabilities, and verify full execution roundtrips without external dependencies.""",
        "modes_pt": """### 2.1 Os 7 Subcomandos Oficiais
| Subcomando | Entrada Suportada | Função |
|---|---|---|
| `compile` | `.flux` / `.fdsl` | Compila diretamente para `.wasm` e/ou `.wat` equivalente a `fluxc --target was-?.0` |
| `validate` | `.wasm` / `.wat` / `.flux` | Executa validação normativa W3C 1.0, 2.0 ou 3.0 (incluindo perfis WA-3.0) |
| `run` | `.wasm` / `.wat` / `.flux` | Executa diretamente na VM interna correspondente (`Was1Vm`, `Was2Vm` ou `Was3Vm`) |
| `wat2was` | `.wat` | Monta código texto WAT para binário `.wasm` validado |
| `was2wat` | `.wasm` | Desmonta binário `.wasm` para texto `.wat` canônico |
| `inspect` | `.wasm` / `.wat` / `.flux` | Inspeciona seções, assinaturas, capacidades W3C e seção custom `'name'` |
| `roundtrip` | `.wasm` / `.wat` / `.flux` | Executa ida e volta `was → wat → was`, validando e comparando paridade de execução |""",
        "modes_en": """### 2.1 The 7 Official Subcommands
| Subcommand | Accepted Input | Purpose |
|---|---|---|
| `compile` | `.flux` / `.fdsl` | Compiles to `.wasm` and/or `.wat` identically to `fluxc --target was-?.0` |
| `validate` | `.wasm` / `.wat` / `.flux` | Runs normative W3C 1.0, 2.0, or 3.0 validation (including WA-3.0 profiles) |
| `run` | `.wasm` / `.wat` / `.flux` | Executes locally inside `Was1Vm`, `Was2Vm`, or `Was3Vm` |
| `wat2was` | `.wat` | Assembles WAT text into validated `.wasm` binary |
| `was2wat` | `.wasm` | Disassembles `.wasm` binary into canonical WAT text |
| `inspect` | `.wasm` / `.wat` / `.flux` | Inspects module sections, W3C feature sets, and custom `'name'` sections |
| `roundtrip` | `.wasm` / `.wat` / `.flux` | Executes `was → wat → was`, checking validation and runtime parity |""",
        "inputs_table_pt": r"""| Opção / Flag | Argumento | Padrão | Descrição |
|---|---|---|---|
| `--was-version`, `--std`, `-s` | `<1.0\|2.0\|3.0\|auto>` | `auto` | Seleciona versão alvo W3C WebAssembly |
| `--profile`, `--was-profile` | `<auto\|full\|linear\|deterministic>` | `auto` | Perfil de validação/execução WA-3.0 |
| `--mvp-single-result` | *nenhum* | `false` | Impõe restrição MVP `\|results\| <= 1` (WA-1.0) |
| `--wat` | *nenhum* | `false` | Em `compile`, emite somente `.wat` |
| `--emit-wat` | *nenhum* | `false` | Em `compile`, emite `.wat` junto com `.wasm` |
| `--no-wasm-names` | *nenhum* | `false` | Omite geração da seção custom `'name'` |
| `--no-run` | *nenhum* | `false` | Pula execução ao executar `roundtrip` |
| `--stdin` | `<texto>` | `""` | Injeta entrada padrão em `run` / `roundtrip` |
| `-o`, `--output` | `<caminho>` | *auto* | Arquivo ou prefixo de saída |
| `-v`, `--version` | *nenhum* | — | Exibe `fluxwas version 1.2.0` |
| `-h`, `--help` | *nenhum* | — | Exibe ajuda completa |""",
        "inputs_table_en": r"""| Option / Flag | Argument | Default | Description |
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
| `-h`, `--help` | *none* | — | Prints help manual |""",
        "outputs_pt": """### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Sucesso** | Módulo compilado, válido, inspecionado ou executado com êxito |
| `1` | **Erro / Validação Reprovada** | Versão inválida, arquivo ausente, erro W3C ou divergência no roundtrip |""",
        "outputs_en": """### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Success** | Compilation, validation, inspection, run, or roundtrip succeeded |
| `1` | **Error / Validation Failed** | Invalid version, missing input file, W3C violation, or roundtrip mismatch |""",
        "examples_pt": """```powershell
fluxwas compile -s 3.0 --emit-wat examples\\Canon\\ExampleOfArithmetic.flux -o build\\arith
fluxwas validate -s 3.0 build\\arith.wasm
fluxwas run -s 3.0 build\\arith.wasm
fluxwas was2wat build\\arith.wasm -o build\\arith_dis.wat
fluxwas roundtrip -s 2.0 build\\arith.wasm
```""",
        "examples_en": """```powershell
fluxwas compile -s 3.0 --emit-wat examples\\Canon\\ExampleOfArithmetic.flux -o build\\arith
fluxwas validate -s 3.0 build\\arith.wasm
fluxwas run -s 3.0 build\\arith.wasm
fluxwas was2wat build\\arith.wasm -o build\\arith_dis.wat
fluxwas roundtrip -s 2.0 build\\arith.wasm
```""",
    },

    "fluxwast": {
        "title_pt": "fluxwast — Executor Oficial Interno de Suítes W3C WebAssembly (.wast)",
        "title_en": "fluxwast — Official Internal W3C WebAssembly .wast Test Script Runner",
        "binary": "bin/fluxwast.exe (Windows) / bin/fluxwast (Linux)",
        "source": "src/tools/fluxwast/FluxWastTool.fdsl",
        "version": "1.2.0",
        "icon": "🧪",
        "desc_pt": """O **`fluxwast`** é o executor oficial e **100% interno** de scripts de teste normativos W3C **`.wast`** para **WebAssembly 1.0, 2.0 e 3.0** ([`fluxwast.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/fluxwast.flux), [`FluxWastTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/FluxWastTool.fdsl) e [`FluxWastEngine.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/FluxWastEngine.fdsl)).

Sem utilizar nenhum executor ou montador externo, ele processa todas as diretivas oficiais W3C (`(module)`, `(module binary ...)`, `(module quote ...)`, `register`, `spectest`, `invoke`, `get`, `assert_return`, `assert_trap`, `assert_exception`, `assert_exhaustion`, `assert_malformed`, `assert_invalid`, `assert_unlinkable`) e executa roundtrip normativo `was2wat → wat2was` nos módulos positivos.""",
        "desc_en": """**`fluxwast`** is TheFlux's official **100% internal** W3C WebAssembly Test Script (`.wast`) runner covering **W3C 1.0, 2.0, and 3.0** ([`fluxwast.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/fluxwast.flux), [`FluxWastTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/FluxWastTool.fdsl), and [`FluxWastEngine.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/FluxWastEngine.fdsl)).

Operating with zero external WebAssembly tools, it handles all official W3C directives (`(module)`, `(module binary ...)`, `(module quote ...)`, `register`, `spectest`, `invoke`, `get`, `assert_return`, `assert_trap`, `assert_exception`, `assert_exhaustion`, `assert_malformed`, `assert_invalid`, `assert_unlinkable`) alongside `was2wat → wat2was` roundtrip checks on valid modules.""",
        "modes_pt": """### 2.1 Detecção Automática de Versão (`auto`) & Modos de Saída
- **Auto-detecção**: infere `3.0` (`assert_exception`, `tag`, `try_table`, `rec`, `struct.`, `array.`, `i31.`, `return_call`), `2.0` (`v128`, `externref`, `ref.null`, `memory.copy`, `table.get`, `trunc_sat`) ou `1.0` conforme caminho/conteúdo do `.wast`.
- **Modo Humano (Padrão)**: imprime `[PASS]`/`[FAIL]` com contadores por categoria (`mod`, `rt`, `mal`, `inv`, `lnk`, `exec`, `asserts`).
- **Modo Máquina (`--machine`)**: emite registros estruturados `FLUXWAST_STAT|...` e `FLUXWAST_ERR|<cat>|<linha>|<msg>` consumidos por [`examples/00_compliance_wast.py`](file:///D:/Projetos/TheFlux/examples/00_compliance_wast.py).""",
        "modes_en": """### 2.1 Automatic Spec Detection (`auto`) & Output Modes
- **Auto-detection**: infers `3.0` (`assert_exception`, `tag`, `try_table`, `rec`, `struct.`, `array.`, `i31.`, `return_call`), `2.0` (`v128`, `externref`, `ref.null`, `memory.copy`, `table.get`, `trunc_sat`), or `1.0` from path or S-expression features.
- **Human Mode (Default)**: prints `[PASS]`/`[FAIL]` with counters (`mod`, `rt`, `mal`, `inv`, `lnk`, `exec`, `asserts`).
- **Machine Mode (`--machine`)**: emits structured `FLUXWAST_STAT|...` and `FLUXWAST_ERR|<cat>|<line>|<msg>` lines consumed by [`examples/00_compliance_wast.py`](file:///D:/Projetos/TheFlux/examples/00_compliance_wast.py).""",
        "inputs_table_pt": r"""| Flag | Argumento | Padrão | Descrição |
|---|---|---|---|
| `-s`, `--std`, `--was-version` | `<1.0\|2.0\|3.0\|auto>` | `auto` | Versão W3C WebAssembly usada na validação/execução |
| `--no-roundtrip` | *nenhum* | `false` | Pula a checagem `was2wat → wat2was` nos módulos positivos |
| `--max-errors` | `<N>` | `50` | Limite de erros detalhados exibidos (`0` = ilimitado) |
| `--machine` | *nenhum* | `false` | Emite protocolo estruturado `FLUXWAST_STAT` / `FLUXWAST_ERR` |
| `--probe-exhaustion` | *nenhum* | `false` | Modo de sonda isolada para diretiva `assert_exhaustion` |
| `--directive-idx` | `<idx>` | `0` | Índice específico da diretiva alvo na sonda isolada |
| `-v`, `--version` | *nenhum* | — | Exibe `fluxwast version 1.2.0` |
| `-h`, `--help` | *nenhum* | — | Exibe ajuda completa |""",
        "inputs_table_en": r"""| Flag | Argument | Default | Description |
|---|---|---|---|
| `-s`, `--std`, `--was-version` | `<1.0\|2.0\|3.0\|auto>` | `auto` | W3C WebAssembly version selector |
| `--no-roundtrip` | *none* | `false` | Skips `was2wat → wat2was` roundtrip checks on positive modules |
| `--max-errors` | `<N>` | `50` | Caps detailed error reporting (`0` = unlimited) |
| `--machine` | *none* | `false` | Emits structured `FLUXWAST_STAT` / `FLUXWAST_ERR` protocol lines |
| `--probe-exhaustion` | *none* | `false` | Isolated probe execution for `assert_exhaustion` directives |
| `--directive-idx` | `<idx>` | `0` | Directive index selector for isolated probing |
| `-v`, `--version` | *none* | — | Prints `fluxwast version 1.2.0` |
| `-h`, `--help` | *none* | — | Displays CLI help |""",
        "outputs_pt": """### 4.1 Códigos de Término e Protocolo
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **100% Aprovado** | Todas as diretivas (`mod`, `rt`, `mal`, `inv`, `lnk`, `exec`) aprovadas |
| `1` | **Falha** | Arquivo inválido ou divergência em alguma asserção normativa |""",
        "outputs_en": """### 4.1 Exit Codes & Machine Output
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **100% Passed** | All W3C directives (`mod`, `rt`, `mal`, `inv`, `lnk`, `exec`) passed |
| `1` | **Failed** | Missing script or at least one normative directive failure |""",
        "examples_pt": """```powershell
fluxwast -s 1.0 vendor\\wa-1.0\\test\\core\\address.wast
fluxwast -s 2.0 vendor\\wa-2.0\\test\\core\\simd_lane.wast
fluxwast -s 3.0 --machine vendor\\wa-3.0\\test\\core\\gc\\struct.wast
```""",
        "examples_en": """```powershell
fluxwast -s 1.0 vendor\\wa-1.0\\test\\core\\address.wast
fluxwast -s 2.0 vendor\\wa-2.0\\test\\core\\simd_lane.wast
fluxwast -s 3.0 --machine vendor\\wa-3.0\\test\\core\\gc\\struct.wast
```""",
    },
}

EXTRA_FVM_DOCS = {
    "FvmBytecode": {
        "pt": """# 📜 Especificação Binária `FLXB v2` e Catálogo dos 68 Opcodes (`FvmOpV2`)

> **Definição em Rust**: [`runtime/crates/fluxvm/src/bytecode.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/bytecode.rs) e [`loader.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/loader.rs)  
> **Emissor no Compilador**: [`src/CompilerLib/backends/vm/VmBinaryEncoder.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/vm/VmBinaryEncoder.fdsl)  
> **Versão Oficial**: `v1.2.0`  
> **Status**: ✅ Especificação Binária Oficial FLXB v2 (`68` opcodes)

---

## 1. Visão Geral do Formato Binário `.fvmbc` (`FLXB v2`)

Na arquitetura **FVM v2**, arquivos `.fvmbc` gerados por `fluxc --target vm` abandonam o antigo formato JSON v1 e utilizam o container binário compacto **little-endian `FLXB v2`**, projetado para mapeamento direto com `O(1)` overhead de validação e despacho em registradores.

### Layout do Arquivo (40-byte Header + 4 Seções)

```text
+---------------------------------------------------------------+
| Header (40 bytes)                                             |
|   [0..4]   magic = "FLXB" (0x4258_4C46 LE)                    |
|   [4..8]   version = 2                                        |
|   [8..12]  flags (u32)                                        |
|   [12..16] num_strings (u32)                                  |
|   [16..20] num_consts (u32)                                   |
|   [20..24] num_funcs (u32)                                    |
|   [24..28] num_globals (u32)                                  |
|   [28..32] total_insns (u32)                                  |
|   [32..40] hdr_hash64 (u64 FNV-1a de integridade)             |
+---------------------------------------------------------------+
| Seção 1: String Pool                                          |
|   Para cada string: len(u32 LE) + bytes UTF-8                 |
+---------------------------------------------------------------+
| Seção 2: Constant Pool (12 bytes por entrada)                 |
|   kind(u8: 0=Nil,1=Bool,2=Int64,3=Float64,4=String) + pad(3B) |
|   + raw64(u64 LE)                                             |
+---------------------------------------------------------------+
| Seção 3: Function Table (FvmFuncV2)                           |
|   key_str_id, name_str_id, num_params, num_regs, code_offset, |
|   code_len, ret_type_tag, is_stdlib, param_type_tags[]        |
+---------------------------------------------------------------+
| Seção 4: Instruction Stream (8 bytes fixos por FvmInsnV2)     |
|   op(u8) | aux(u8) | dst(u16 LE) | imm32(u32 LE: s1 | s2<<16) |
+---------------------------------------------------------------+
```

---

## 2. Formato de Instrução (`FvmInsnV2` — 8 Bytes Fixos)

Cada instrução da FVM v2 possui exatamente **8 bytes** (`#[repr(C)]`, verificada em tempo de compilação com `size_of::<FvmInsnV2>() == 8`):
- `op` (`u8`): Código de operação (`0..=67` em `FvmOpV2`).
- `aux` (`u8`): Sub-operação / flag auxiliar.
- `dst` (`u16`): Índice do registrador de destino (`0xFFFF` = `FVM_REG_NONE`).
- `imm32` (`u32`): Dois registradores fonte `s1 = imm32 & 0xFFFF` e `s2 = imm32 >> 16`, ou índice imediato de 32 bits.

---

## 3. Catálogo Oficial dos 68 Opcodes (`FvmOpV2`: `0..=67`)

| Faixa | Categoria | Opcodes (`ID = Mnemônico`) |
| :---: | :--- | :--- |
| `0–4` | **Controle & Registradores** | `0=Nop`, `1=Halt`, `2=LoadConst`, `3=Mov`, `4=Alloc` |
| `5–13` | **Aritmética Geral** | `5=Add`, `6=Sub`, `7=Mul`, `8=DivF`, `9=DivI`, `10=Rem`, `11=Pow`, `12=Root`, `13=Neg` |
| `14–20` | **Bitwise** | `14=Band`, `15=Bor`, `16=Bxor`, `17=Bshl`, `18=Bshr`, `19=Bshru`, `20=Bnot` |
| `21–31` | **Relacional, Lógica & Pertinência** | `21=Eq`, `22=Ne`, `23=Lt`, `24=Le`, `25=Gt`, `26=Ge`, `27=And`, `28=Or`, `29=Not`, `30=In`, `31=Range` |
| `32–35` | **Desvio & Fluxo** | `32=Jmp`, `33=Jif`, `34=Jit`, `35=ShortCircuit` |
| `36–41` | **Chamadas, ABI & Retorno** | `36=Arg1`, `37=Arg2`, `38=CallLocal`, `39=CallSym`, `40=CallIntrinsic`, `41=Emit` |
| `42–57` | **Tipos Compostos & Coleções** | `42=ConstComplex`, `43=ListInit`, `44=ListPush`, `45=MapInit`, `46=MapSet`, `47=SetInit`, `48=SetAdd`, `49=StructInit`, `50=StructSetField`, `51=GetIndex`, `52=SetIndex`, `53=GetSlice`, `54=GetField`, `55=SetField`, `56=CollLen`, `57=CollGet` |
| `58–63` | **Runtime, Dataflow & Globais** | `58=IsList`, `59=DataflowJoin`, `60=Cast`, `61=Print`, `62=LoadGlobal`, `63=StoreGlobal` |
| `64–67` | **Fast-Path Int64 Direto** | `64=AddI64`, `65=SubI64`, `66=MulI64`, `67=IncI64` |

---

## 4. Valores Tagged em Memória (`FvmVal` — 16 Bytes)

Todos os valores de registradores utilizam a estrutura `FvmVal` de **16 bytes** com variantes `FvmValTag` (`0..=11`):
- `0=Nil`, `1=Bool`, `2=Int`, `3=Float`, `4=String`, `5=List`, `6=Map`, `7=Set`, `8=Struct`, `9=Complex`, `10=Outcome` (`FvmOutcome`: `.val`, `.is_fail`, `.msg`), `11=Range` (`FvmRange`).
""",
        "en": """# 📜 Binary Format `FLXB v2` Specification & 68-Opcode Catalog (`FvmOpV2`)

> **Rust Implementation**: [`runtime/crates/fluxvm/src/bytecode.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/bytecode.rs) and [`loader.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/loader.rs)  
> **Compiler Emitter**: [`src/CompilerLib/backends/vm/VmBinaryEncoder.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/vm/VmBinaryEncoder.fdsl)  
> **Official Version**: `v1.2.0`  
> **Status**: ✅ Official Binary Specification FLXB v2 (`68` opcodes)

---

## 1. Overview of Binary `.fvmbc` Container (`FLXB v2`)

In **FVM v2**, `.fvmbc` outputs emitted by `fluxc --target vm` replace legacy JSON bytecode with a compact **little-endian `FLXB v2`** register-machine binary container designed for fast validation, minimal allocations, and direct `O(1)` register dispatch.

### File Layout (40-byte Header + 4 Sections)

```text
+---------------------------------------------------------------+
| Header (40 bytes)                                             |
|   [0..4]   magic = "FLXB" (0x4258_4C46 LE)                    |
|   [4..8]   version = 2                                        |
|   [8..12]  flags (u32)                                        |
|   [12..16] num_strings (u32)                                  |
|   [16..20] num_consts (u32)                                   |
|   [20..24] num_funcs (u32)                                    |
|   [24..28] num_globals (u32)                                  |
|   [28..32] total_insns (u32)                                  |
|   [32..40] hdr_hash64 (u64 FNV-1a integrity hash)             |
+---------------------------------------------------------------+
| Section 1: String Pool                                        |
|   Per entry: len(u32 LE) + UTF-8 bytes                        |
+---------------------------------------------------------------+
| Section 2: Constant Pool (12 bytes per entry)                 |
|   kind(u8: 0=Nil,1=Bool,2=Int64,3=Float64,4=String) + pad(3B) |
|   + raw64(u64 LE)                                             |
+---------------------------------------------------------------+
| Section 3: Function Table (FvmFuncV2)                         |
|   key_str_id, name_str_id, num_params, num_regs, code_offset, |
|   code_len, ret_type_tag, is_stdlib, param_type_tags[]        |
+---------------------------------------------------------------+
| Section 4: Instruction Stream (fixed 8-byte FvmInsnV2)        |
|   op(u8) | aux(u8) | dst(u16 LE) | imm32(u32 LE: s1 | s2<<16) |
+---------------------------------------------------------------+
```

---

## 2. Instruction Encoding (`FvmInsnV2` — Fixed 8 Bytes)

Every FVM v2 instruction is **8 bytes** wide (`#[repr(C)]`, compile-time asserted `size_of::<FvmInsnV2>() == 8`):
- `op` (`u8`): Opcode discriminant (`0..=67` in `FvmOpV2`).
- `aux` (`u8`): Auxiliary sub-opcode / flag byte.
- `dst` (`u16`): Destination register index (`0xFFFF` = `FVM_REG_NONE`).
- `imm32` (`u32`): Packed source registers `s1 = imm32 & 0xFFFF` and `s2 = imm32 >> 16`, or 32-bit immediate index.

---

## 3. Official Catalog of All 68 Opcodes (`FvmOpV2`: `0..=67`)

| Range | Category | Opcodes (`ID = Variant`) |
| :---: | :--- | :--- |
| `0–4` | **Control & Registers** | `0=Nop`, `1=Halt`, `2=LoadConst`, `3=Mov`, `4=Alloc` |
| `5–13` | **Arithmetic** | `5=Add`, `6=Sub`, `7=Mul`, `8=DivF`, `9=DivI`, `10=Rem`, `11=Pow`, `12=Root`, `13=Neg` |
| `14–20` | **Bitwise** | `14=Band`, `15=Bor`, `16=Bxor`, `17=Bshl`, `18=Bshr`, `19=Bshru`, `20=Bnot` |
| `21–31` | **Comparison, Logic & Membership** | `21=Eq`, `22=Ne`, `23=Lt`, `24=Le`, `25=Gt`, `26=Ge`, `27=And`, `28=Or`, `29=Not`, `30=In`, `31=Range` |
| `32–35` | **Branches & Short-Circuit** | `32=Jmp`, `33=Jif`, `34=Jit`, `35=ShortCircuit` |
| `36–41` | **Calls, ABI & Outcomes** | `36=Arg1`, `37=Arg2`, `38=CallLocal`, `39=CallSym`, `40=CallIntrinsic`, `41=Emit` |
| `42–57` | **Composites & Collections** | `42=ConstComplex`, `43=ListInit`, `44=ListPush`, `45=MapInit`, `46=MapSet`, `47=SetInit`, `48=SetAdd`, `49=StructInit`, `50=StructSetField`, `51=GetIndex`, `52=SetIndex`, `53=GetSlice`, `54=GetField`, `55=SetField`, `56=CollLen`, `57=CollGet` |
| `58–63` | **Runtime, Dataflow & Globals** | `58=IsList`, `59=DataflowJoin`, `60=Cast`, `61=Print`, `62=LoadGlobal`, `63=StoreGlobal` |
| `64–67` | **Specialized Int64 Fast-Path** | `64=AddI64`, `65=SubI64`, `66=MulI64`, `67=IncI64` |

---

## 4. Tagged Runtime Values (`FvmVal` — 16 Bytes)

Register slots store 16-byte `FvmVal` tagged values with `FvmValTag` (`0..=11`):
- `0=Nil`, `1=Bool`, `2=Int`, `3=Float`, `4=String`, `5=List`, `6=Map`, `7=Set`, `8=Struct`, `9=Complex`, `10=Outcome` (`FvmOutcome`: `.val`, `.is_fail`, `.msg`), `11=Range` (`FvmRange`).
""",
    },
    "FvmClient": {
        "pt": """# 🔌 Conector FDSL e Interface de Agente `FvmClient`

> **Código-Fonte do Agente**: [`src/tools/fluxvm/FvmClient.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FvmClient.fdsl)  
> **Contrato Canônico**: [`src/tools/fluxvm/FvmContract.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FvmContract.fdsl)  
> **Versão Oficial**: `v1.2.0`  
> **Status**: ✅ Conector Oficial Cross-Platform (Windows Named Pipe / POSIX Unix Socket)

---

## 1. Visão Geral

O módulo [`src/tools/fluxvm/`](file:///D:/Projetos/TheFlux/src/tools/fluxvm) expõe o cliente programático em TheFlux para acionar o binário nativo [`fluxvm`](fluxvm.md), resolver sua localização cross-platform e despachar bytecodes binários **`FLXB v2`** localmente ou via IPC residente.

---

## 2. Especificação do Contrato `FvmContract`

```flux
contract (FvmContract) {
      #L Resolve caminho cross-platform do executavel fluxvm
      op fvmResolveBin () as string

      #L Injeta bytecode .fvmbc (FLXB v2 hex) no servico residente via IPC
      op fvmInjectBytecode (as string: bytecode_hex, as string: stdin_text) as map

      #L Executa arquivo de bytecode .fvmbc (auto-detecta servico ativo ou fallback local)
      op fvmExecuteFile (as string: fvmbc_path, as string: stdin_text) as map

      #L Checa se o servico residente fluxvm esta ativo e respondendo
      op fvmIsServiceActive () as bool
}
```

### Operações Disponíveis
- **`fvmResolveBin () as string`**: localiza `.\\bin\\fluxvm.exe` / `./bin/fluxvm` ou `$FLUX_HOME/bin/fluxvm*` conforme a plataforma (`stdOsPlatform()`).
- **`fvmIsServiceActive () as bool`**: invoca `fluxvm --ping` e retorna `true` quando o daemon/serviço ativo responde com código `0`.
- **`fvmExecuteFile (fvmbc_path, stdin_text) as map`**: executa arquivo `.fvmbc` passando opcionalmente `--stdin`, retornando `{ "success": true, "stdout": ... }`.
- **`fvmInjectBytecode (bytecode_hex, stdin_text) as map`**: grava temporariamente o payload hexadecimal `FLXB v2` via `stdIoWriteHexFile`, executa `fluxvm --inject` e remove o arquivo temporário.

---

## 3. Exemplo de Uso Canônico

```flux
use RuntimeStdLib
use FvmClient

program (ExampleOfFvmClient) {
      mut as bool: active = FvmClient::fvmIsServiceActive()
      println("FVM Service ativo? " + active)
      mut as string: bin_path = FvmClient::fvmResolveBin()
      println("Binario FVM: " + bin_path)
}
```
""",
        "en": """# 🔌 FDSL Connector and Agent Interface `FvmClient`

> **Agent Implementation**: [`src/tools/fluxvm/FvmClient.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FvmClient.fdsl)  
> **Canonical Contract**: [`src/tools/fluxvm/FvmContract.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FvmContract.fdsl)  
> **Official Version**: `v1.2.0`  
> **Status**: ✅ Official Cross-Platform FDSL Client (Windows Named Pipe / POSIX Unix Socket)

---

## 1. Overview

The [`src/tools/fluxvm/`](file:///D:/Projetos/TheFlux/src/tools/fluxvm) package exposes TheFlux's programmatic agent interface for locating the native [`fluxvm`](fluxvm.md) binary and dispatching **`FLXB v2`** binary bytecodes locally or via resident IPC.

---

## 2. `FvmContract` Specification

```flux
contract (FvmContract) {
      #L Resolve cross-platform path to fluxvm binary
      op fvmResolveBin () as string

      #L Inject .fvmbc (FLXB v2 hex) bytecode into active resident service via IPC
      op fvmInjectBytecode (as string: bytecode_hex, as string: stdin_text) as map

      #L Execute .fvmbc bytecode file (auto-detects active service or local fallback)
      op fvmExecuteFile (as string: fvmbc_path, as string: stdin_text) as map

      #L Check whether resident fluxvm service is active and responsive
      op fvmIsServiceActive () as bool
}
```

### Exported Operations
- **`fvmResolveBin () as string`**: resolves `.\\bin\\fluxvm.exe` / `./bin/fluxvm` or `$FLUX_HOME/bin/fluxvm*` via `stdOsPlatform()`.
- **`fvmIsServiceActive () as bool`**: executes `fluxvm --ping` returning `true` when the resident daemon responds with exit code `0`.
- **`fvmExecuteFile (fvmbc_path, stdin_text) as map`**: executes a `.fvmbc` file with optional `--stdin`, returning `{ "success": true, "stdout": ... }`.
- **`fvmInjectBytecode (bytecode_hex, stdin_text) as map`**: materializes `FLXB v2` hex payload via `stdIoWriteHexFile`, dispatches `fluxvm --inject`, and cleans up temporary files.

---

## 3. Canonical Usage Example

```flux
use RuntimeStdLib
use FvmClient

program (ExampleOfFvmClient) {
      mut as bool: active = FvmClient::fvmIsServiceActive()
      println("FVM Service active? " + active)
      mut as string: bin_path = FvmClient::fvmResolveBin()
      println("FVM Binary: " + bin_path)
}
```
""",
    },
}


def generate_tool_doc_pt(tool_name: str, meta: dict) -> str:
    icon = meta.get("icon", "🛠️")
    lines = [
        f"# {icon} `{tool_name}` — {meta['title_pt']}",
        "",
        f"> **Binário Canônico**: `{meta['binary']}`  ",
        f"> **Código-Fonte**: [`{meta['source']}`](file:///D:/Projetos/TheFlux/{meta['source']})  ",
        f"> **Versão Oficial**: `v{meta['version']}`  ",
        f"> **Status**: ✅ Homologado no ecossistema TheFlux v1.2.0",
        "",
        "---",
        "",
        "## 1. Visão Geral e Funcionalidades",
        "",
        meta["desc_pt"],
        "",
        "---",
        "",
        "## 2. Modos de Operação e Arquitetura",
        "",
        meta["modes_pt"],
        "",
        "---",
        "",
        "## 3. Especificação de Entradas e Opções de Linha de Comando",
        "",
        meta["inputs_table_pt"],
        "",
        "---",
        "",
        "## 4. Especificação de Retornos e Saídas",
        "",
        meta["outputs_pt"],
        "",
        "---",
        "",
        "## 5. Exemplos Canônicos de Uso",
        "",
        meta["examples_pt"],
    ]
    return "\n".join(lines) + "\n"


def generate_tool_doc_en(tool_name: str, meta: dict) -> str:
    icon = meta.get("icon", "🛠️")
    lines = [
        f"# {icon} `{tool_name}` — {meta['title_en']}",
        "",
        f"> **Canonical Binary**: `{meta['binary']}`  ",
        f"> **Source Code**: [`{meta['source']}`](file:///D:/Projetos/TheFlux/{meta['source']})  ",
        f"> **Official Version**: `v{meta['version']}`  ",
        f"> **Status**: ✅ Certified across TheFlux v1.2.0 ecosystem",
        "",
        "---",
        "",
        "## 1. Overview and Capabilities",
        "",
        meta["desc_en"],
        "",
        "---",
        "",
        "## 2. Operational Modes & Architecture",
        "",
        meta["modes_en"],
        "",
        "---",
        "",
        "## 3. Input Specification and Command-Line Options",
        "",
        meta["inputs_table_en"],
        "",
        "---",
        "",
        "## 4. Return and Output Specifications",
        "",
        meta["outputs_en"],
        "",
        "---",
        "",
        "## 5. Canonical Usage Examples",
        "",
        meta["examples_en"],
    ]
    return "\n".join(lines) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description="TheFlux Canonical Tools & FVM v2 Docs Generator")
    parser.add_argument("--verify", action="store_true", help="Verify existing tool docs without re-writing")
    args = parser.parse_args()

    DOCS_PT_DIR.mkdir(parents=True, exist_ok=True)
    DOCS_EN_DIR.mkdir(parents=True, exist_ok=True)

    print("=" * 70)
    print("🛠️ TheFlux — Gerador de Documentação das Ferramentas & FVM v2 (docs/*/tools)")
    print(f"   Destino PT: {DOCS_PT_DIR}")
    print(f"   Destino EN: {DOCS_EN_DIR}")
    print("=" * 70)

    errors = []
    total_pairs = 0

    for tool_name, meta in TOOLS_METADATA.items():
        pt_file = DOCS_PT_DIR / f"{tool_name}.md"
        en_file = DOCS_EN_DIR / f"{tool_name}.md"
        pt_content = generate_tool_doc_pt(tool_name, meta)
        en_content = generate_tool_doc_en(tool_name, meta)
        total_pairs += 1
        if not args.verify:
            pt_file.write_text(pt_content, encoding="utf-8")
            en_file.write_text(en_content, encoding="utf-8")
            print(f"  [+] Gerado: {tool_name}.md (PT e EN)")
        else:
            if not pt_file.exists() or pt_file.read_text(encoding="utf-8") != pt_content:
                errors.append(f"Documento PT ausente ou desatualizado: {pt_file.name}")
            if not en_file.exists() or en_file.read_text(encoding="utf-8") != en_content:
                errors.append(f"Documento EN ausente ou desatualizado: {en_file.name}")

    for doc_name, data in EXTRA_FVM_DOCS.items():
        pt_file = DOCS_PT_DIR / f"{doc_name}.md"
        en_file = DOCS_EN_DIR / f"{doc_name}.md"
        pt_content = data["pt"].strip() + "\n"
        en_content = data["en"].strip() + "\n"
        total_pairs += 1
        if not args.verify:
            pt_file.write_text(pt_content, encoding="utf-8")
            en_file.write_text(en_content, encoding="utf-8")
            print(f"  [+] Gerado: {doc_name}.md (PT e EN)")
        else:
            if not pt_file.exists() or pt_file.read_text(encoding="utf-8") != pt_content:
                errors.append(f"Documento FVM/Tool PT ausente ou desatualizado: {pt_file.name}")
            if not en_file.exists() or en_file.read_text(encoding="utf-8") != en_content:
                errors.append(f"Documento FVM/Tool EN ausente ou desatualizado: {en_file.name}")

    print("=" * 70)
    if errors:
        print(f"❌ {len(errors)} erro(s) encontrados na verificação:")
        for e in errors:
            print(f"  - {e}")
        return 1

    action = "verificados" if args.verify else "gerados"
    print(f"✅ Sucesso: {total_pairs} pares de documentação em tools/ {action} com paridade 1:1!")
    print("=" * 70)
    return 0


if __name__ == "__main__":
    sys.exit(main())
