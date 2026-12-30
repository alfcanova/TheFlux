# ⚡ `fluxvm` — fluxvm — Máquina Virtual Rápida FVM v2 (Rust Runtime, IPC & Serviço OS)

> **Binário Canônico**: `bin/fluxvm.exe (Windows) / bin/fluxvm (Linux)`  
> **Código-Fonte**: [`runtime/crates/fluxvm/src/main.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs)  
> **Versão Oficial**: `v1.2.0`  
> **Status**: ✅ Homologado no ecossistema TheFlux v1.2.0

---

## 1. Visão Geral e Funcionalidades

O **`fluxvm`** é a Máquina Virtual Rápida de **2ª Geração (FVM v2)** da linguagem TheFlux, integralmente implementada em **Rust** ([`runtime/crates/fluxvm/`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs)) sobre a biblioteca compartilhada do runtime [`libfluxrt`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/lib.rs) — complementada pelo CLI/cliente self-hosted em [`src/tools/fluxvm/`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FluxVmTool.fdsl).

Diferente do protótipo legado C v1 baseado em JSON, a **FVM v2** executa exclusivamente bytecode binário de registradores **`FLXB v2`** (`.fvmbc`), possui cache LRU em memória no daemon residente (`cache.rs`) e oferece IPC cross-platform de baixíssima latência via **Named Pipe** no Windows (`\\.\pipe\theflux_fvm` / Serviço SCM) e **Unix Domain Socket** / **`systemd`** no Linux (`/run/theflux/fvm.sock` ou `$XDG_RUNTIME_DIR/theflux_fvm.sock` / `/tmp/theflux_fvm_<uid>.sock`).

---

## 2. Modos de Operação e Arquitetura

### 2.1 Arquitetura Interna do Crate `fluxvm` (Rust)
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
- Conector programático FDSL (`FvmContract` / `FvmClient`): [`FvmClient.md`](FvmClient.md)

---

## 3. Especificação de Entradas e Opções de Linha de Comando

| Opção / Flag | Argumento | Descrição |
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
| `-h`, `--help` | *nenhum* | Exibe uso e flags |

---

## 4. Especificação de Retornos e Saídas

### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Sucesso** | Execução do bytecode concluída com `exit_code == 0` ou comando de serviço atendido |
| `1` | **Erro / Serviço Inativo** | Bytecode inválido/inexistente, `--status`/`--stats`/`--inject` sem daemon ativo |

---

## 5. Exemplos Canônicos de Uso

```powershell
fluxc --target vm -o build\app examples\Canon\ExampleOfArithmetic.flux
fluxvm --local build\app.fvmbc
fluxvm --daemon
fluxvm --ping
fluxvm --bench build\app.fvmbc -n 500
```
