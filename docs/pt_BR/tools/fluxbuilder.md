# 🛠️ `fluxbuilder` — fluxbuilder — Utilitário de Scaffolding, Hardware Probe, Sonda Poliglota e Diagnóstico

> **Binário Canônico**: `bin/fluxbuilder.exe (Windows) / bin/fluxbuilder (Linux)`  
> **Código-Fonte**: [`src/tools/fluxbuilder/fluxbuilder.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxbuilder/fluxbuilder.flux)  
> **Versão Oficial**: `v1.2.0`  
> **Status**: ✅ Homologado no ecossistema TheFlux v1.2.0

---

## 1. Visão Geral e Funcionalidades

O **`fluxbuilder`** é o utilitário nativo de gerenciamento do ciclo inicial de projetos TheFlux. Oferece um assistente interativo (*Wizard*), modo não-interativo para CI/CD, **Reparo Idempotente** (`--repair`), **Diagnóstico de Ambiente** (`--doctor`), **Inventário Nativo de Hardware** (`-H` / `--hw`) integrado à `OsHardware` e **Sonda de Toolchains Poliglotas** (`--polyglot-probe`).

Ao inicializar ou reparar projetos, o `fluxbuilder` detecta automaticamente a CPU/ISA do host para recomendar perfis de otimização (`--opt-profile portable|native`), verifica o runtime Rust (`lib/libfluxrt.a` e `lib/fluxrt.lib`) e valida os compiladores externos instalados no sistema (C, C++, Rust, Zig, Go, CUDA, Python, Pascal, Fortran e ASM/NASM).

---

## 2. Modos de Operação e Arquitetura

### 2.1 Assistente Interativo (Modo Wizard)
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
- **`--polyglot-probe`**: testa todas as toolchains nativas suportadas pelo compilador poliglota (`C`, `C++`, `Rust`, `Zig`, `Fortran`, `Pascal`, `NASM/ASM`, `Go`, `CUDA`, `Python`) exibindo versão detectada ou estado `[AUSENTE]` (`POLY001`).

---

## 3. Especificação de Entradas e Opções de Linha de Comando

| Flag Curta | Flag Longa | Argumento | Padrão | Descrição |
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
| `-v` | `--version` | *nenhum* | — | Exibe a versão oficial do utilitário |

---

## 4. Especificação de Retornos e Saídas

### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Sucesso** | Projeto criado/reparado ou sonda executada com sucesso |
| `1` / `2` | **Erro de Validação ou Ambiente** | E-mail inválido no modo não-interativo (`2`) ou falha de ambiente no doctor (`1`) |

### 4.2 Artefatos Gerados
- `project_config.yaml` / manifestos do projeto, `src/main.flux`, `tests/`, `docs/`, `.gitignore`, `README.md`, `LICENSE`.

---

## 5. Exemplos Canônicos de Uso

```powershell
fluxbuilder
fluxbuilder MeuServicoWeb
fluxbuilder --polyglot-probe
fluxbuilder --hw
fluxbuilder -n --name api_gateway --email dev@empresa.com --db PostgreSQL --opt-profile native
fluxbuilder --repair .
```
