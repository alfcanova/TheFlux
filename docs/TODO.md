# TheFlux — TODO Mestre: Runtime 100% Self-Hosted, `LowLevelStdLib` Real & Integração Poliglota

> **Versão base**: `1.1.0` | **Data**: 2026-12-28
> **Contexto concluído anteriormente**: Bootstrap 100% self-hosted (`stage2.ll == stage3.ll`), WebAssembly 1.0 / 2.0 / 3.0, FVM v2 binária (`FLXB`), arquitetura multi-alvo (`x86_64`, `aarch64`, `riscv64`), detecção de hardware/ISA/GPU VRAM e migração do runtime `libfluxrt.a` de C para Rust (Fases 0–4 concluídas com `533/533` símbolos ABI no Windows).

> [!IMPORTANT]
> **Diretrizes Aprovadas**:
> 1. **Zero Simulação — Tudo em `stdlib/LowLevelStdLib`**: Toda a camada de memória bruta, buffers, blocos, atômicos, TLS, intrínsecos de CPU, bindings de SO e interoperabilidade poliglota é consolidada em [`stdlib/LowLevelStdLib/`](../stdlib/LowLevelStdLib/), substituindo integralmente a simulação por `map` hoje existente em `LowLevelMemoryAccess`, `LowLevelBlockMemory` e `LowLevelBuffer` por **memória real em RAM**.
> 2. **Sequenciamento Seguro (Stage-0 Completo)**: Concluir primeiro o **Pré-Requisito (Fases 5 e 6 da migração Rust)** (`fluxvm` v2 + serviços Windows/Linux em Rust + cross-compile `x86_64`/`aarch64`/`riscv64`), congelando o runtime Rust validado como Stage-0 antes de iniciar a Fase 0 do runtime em TheFlux.
> 3. **Gramática Limpa + StdLib-First**: Palavras-chave explícitas (`extern`, `export`, `foreign`, `inline`, `repr`) na EBNF; `rawptr` + operações de `LowLevelStdLib` dentro de `unsafe` (sem sintaxe `*T`) + `repr(C) struct` na Fase 2B; caminho pragmático chamando APIs oficiais do SO (`ucrt`/`kernel32`/Win32 e `libc`/`libpthread`/`libdl`).
> 4. **Integração Poliglota Real (External & Inline)**: Suporte nativo (Fase 3B) para integrar código **externo** e **inline** em **qualquer linguagem instalada no sistema** — **C, C++, Rust, Zig, Pascal (FPC), Fortran (gfortran/flang), ASM (NASM/GAS/LLVM IAS)** e extensível para qualquer outra toolchain (`Go`, `Nim`, `Odin`, `D`, `Ada`, `Swift`) via registro configurável — **sem simulação** (compilação real em `.o`/`.a`/`.bc` com Cross-Language LTO no backend LLVM e carregamento real `.dll`/`.so` nos modos `in`/`vmr`).

---

## 1. Objetivo, Política de Zero Simulação e Estratégia de Bootstrap

- **Objetivo Final**: Escrever 100% de `libfluxrt.a` (todos os **533 símbolos** de [`runtime/abi_baseline_symbols.txt`](../runtime/abi_baseline_symbols.txt)) e do motor `fluxvm` (standalone + serviço Windows/Linux) em **TheFlux puro**, além de dotar a linguagem de uma `LowLevelStdLib` 100% real e de interoperabilidade poliglota externa/inline com qualquer compilador disponível no sistema.
- **Regra Inegociável — Zero Simulação**:
  - Nenhuma operação de memória, registrador, CPU, chamada de SO ou bloco estrangeiro (`foreign`/`inline`/`extern`) pode retornar valores falsos, simulados em `map` ou stubs silenciosos.
  - Se uma toolchain externa solicitada (`zig`, `fpc`, `gfortran`, `nasm`, `rustc`, `clang`, etc.) ou instrução de hardware não existir no alvo/host, o compilador emite diagnóstico explícito (`POLY001`/`POLY002`/`SEM018`) e aborta a compilação.
- **Estratégia Anti-Dependência Circular (Seed Stage-0)**:

```mermaid
flowchart LR
    P56["Pre-requisito: Rust Fases 5-6 (libfluxrt.a 533/533 + fluxvm + Linux x86_64/aarch64/riscv64)"] --> S1["Stage-1: fluxc com --freestanding, --lib, extern/export, LowLevelStdLib real & Poliglota"]
    S1 --> RT["fluxc --lib --freestanding runtime_flux/ -> libfluxrt_flux.a (533/533)"]
    S1 --> S2["Stage-2: fluxc compilado + linkado com libfluxrt_flux.a"]
    RT --> S2
    S2 --> S3["Stage-3: fluxc(Stage-2) compila src/main.flux -> stage3.ll"]
    S3 --> FP{"SHA-256(stage2.ll) == SHA-256(stage3.ll)?"}
    FP -->|Sim| OK["Compilador + Runtime + VM 100% TheFlux (Rust/C -> Deprecated/)"]
```

---

## 2. Análise Arquitetural: `LowLevelStdLib` vs. Primitivas do Compilador

### 2.1 Matriz Consolidada dos 5 Bloqueios + Interoperabilidade Poliglota

| # | Recurso / Bloqueio | Camada Principal | Por que / Evidência no Código Atual | Solução Adotada |
|---|---|---|---|---|
| **1** | **Modo `no_std` / `--freestanding`** | **Compilador** (inviável como StdLib) | `src/CompilerLib/backends/llvm/LlvmBackend.fdsl` (L6488–6655) emite fixamente ~170 `declare ... @flux_*` e constructos de alto nível (`+` string, `list`/`map`, `print`) geram chamadas implícitas ao runtime. | Flag `--freestanding` em `src/main.flux` + guarda semântica `SEM016` + auditoria pós-IR (`0` refs `@flux_*`). |
| **2** | **FFI C (`extern`) e Exportação ABI (`export`)** | **Compilador (mecanismo) + `LowLevelStdLib` (bindings SO)** | `LlvmBackend.fdsl` (L6748) emite toda função de usuário como `define %flux.result @uf_<agent>__<op>(i64 ...)`. | Keywords `extern "<abi>" contract` e `export "<abi>" op` no parser/FMIR/LLVM; bindings `SysLibc`, `SysWin32`, `SysPosix` dentro de `stdlib/LowLevelStdLib/`. |
| **3** | **Memória Real, Buffers, Blocos, Atômicos e TLS em `unsafe`** | **`stdlib/LowLevelStdLib` (lowering direto no LLVM + runtime real em `in`/`vmr`)** | `LowLevelMemoryAccess.fdsl`, `LowLevelBlockMemory.fdsl` e `LowLevelBuffer.fdsl` simulam RAM em um `map`. | **Remover 100% da simulação em `map`**. Unificar tudo em `stdlib/LowLevelStdLib/` operando sobre `rawptr` real (`inttoptr`/`load`/`store`/`@llvm.memcpy`/`atomicrmw`/`cmpxchg`/`thread_local`) dentro de `unsafe`, + `repr(C) struct` na Fase 2B. |
| **4** | **Hardware Intrinsics & Inline ASM Real** | **`stdlib/LowLevelStdLib` + bloco `inline "asm"` no Compilador** | `ExampleOfUseDslStdLib_DslAsmContract.flux` é apenas interpretador DSL. | `LowLevelCpuIntrinsic.fdsl` (`cpuid`, `xgetbv`, `rdtsc`, `mrs`, `csrr`, `ctlz`/`cttz`/`ctpop`/`bswap`, fences) **+** suporte a `inline "asm"` real emitido diretamente como LLVM IR `call ... asm ...`. |
| **5** | **Modo `--lib` / `--emit-obj`, reachability sem `@main` e `i128`** | **Compilador** (inviável como StdLib) | `LlvmBackend.fdsl` (L530–585) só inicia reachability em `main_ins` e (L6758) sempre emite `@main`. | `--lib` / `--emit-obj`, reachability a partir dos símbolos `export`, `clang -c` + `llvm-ar rcs`, e suporte ABI `int128`/`uint128` para `__divti3..__udivmodti4`. |
| **6** | **Integração Poliglota Real (C, C++, Rust, Zig, Pascal, Fortran, ASM, etc.)** | **Compilador (`ForeignUnitExtractor` + `PolyglotToolchain`) + `LowLevelStdLib::LowLevelPolyglot`** | Nenhuma ponte multi-linguagem existe hoje no `fluxc` nem no `fluxbuilder`. | `extern "<lang>" from/file` + `foreign "<lang>" { ... }` + `inline "<lang>" (...) { ... }`; compilação real via compilador do sistema (`.bc` com Cross-Language LTO quando LLVM; `.o`/`.a` quando GCC/FPC/GFortran/NASM; `.dll`/`.so` dinâmico em `in`/`vmr`). |

### 2.2 Arquitetura Consolidada em Camadas

```mermaid
flowchart TD
    APP["Aplicacoes & Ferramentas (.flux): fluxc, fluxfmt, fluxlinter, fluxbuilder, fluxlsp, fluxwas"]
    STD["StdLibs de Alto Nivel (stdlib/*StdLib): String, List, Map, Io, Os, DateTime, Net, Db, Gfx"]
    POLY["Codigo Estrangeiro Real (extern / foreign / inline): C | C++ | Rust | Zig | Pascal | Fortran | ASM | Custom"]
    RT["Runtime Self-Hosted Freestanding (runtime_flux/*.fdsl) — 533 simbolos export C"]
    FVM["VM Self-Hosted (src/tools/fluxvm/*.flux) — fluxvm v2 + Servico Windows/Linux"]
    LL["stdlib/LowLevelStdLib (100% REAL, ZERO SIMULACAO): RawMem | MemoryAccess | BlockMemory | Buffer | Atomics | Tls | CpuIntrinsic | SysLibc | SysWin32 | SysPosix | Polyglot"]
    LLVM["LlvmBackend.fdsl (--freestanding --lib): LLVM IR puro + Inline ASM + Cross-Language LTO (.bc/.o)"]
    OS["APIs Nativas do SO: Windows (ucrt, kernel32, ws2_32, advapi32, dxgi, iphlpapi, setupapi, gdi32, user32) | Linux (libc, libpthread, libdl, libm)"]

    APP --> STD
    APP --> POLY
    STD --> RT
    FVM --> RT
    RT --> LL
    FVM --> LL
    POLY --> LLVM
    LL --> LLVM
    LLVM --> OS
```

### 2.3 Nova Estrutura Unificada de `stdlib/LowLevelStdLib/` (Zero Simulação)

```text
stdlib/LowLevelStdLib/
├── LowLevelStdLib.fdsl            # Manifesto agregador mestre
├── LowLevelConstants.fdsl         # Constantes reais de arquitetura/largura/limites
├── LowLevelBitwise.fdsl           # Operacoes bit a bit nativas
├── LowLevelShiftRotate.fdsl       # Shifts e rotacoes (@llvm.fshl / @llvm.fshr)
├── LowLevelBitInspection.fdsl     # CLZ/CTZ/POPCNT reais (@llvm.ctlz / @llvm.cttz / @llvm.ctpop)
├── LowLevelEndianness.fdsl        # BSWAP real (@llvm.bswap.i16/i32/i64)
├── LowLevelAlignment.fdsl         # Alinhamento e sizeof/alignof
├── LowLevelRawMem.fdsl            # [NEW] rawptr, load/store u8..u64/i8..i64/f32/f64/ptr, offset, stackAlloc, callPtr0..6, fnAddr, cstrLit
├── LowLevelMemoryAccess.fdsl      # [REFACTOR] 100% RAM REAL (alloc/free + peek/poke sobre rawptr; ZERO map simulado!)
├── LowLevelBlockMemory.fdsl       # [REFACTOR] 100% REAL (@llvm.memcpy / @llvm.memmove / @llvm.memset / memcmp; ZERO map simulado!)
├── LowLevelBuffer.fdsl            # [REFACTOR] 100% BUFFER CONTIGUO REAL EM RAM (realloc/free + leitura/escrita direta; ZERO map simulado!)
├── LowLevelAtomics.fdsl           # [NEW] load/store/fetchAdd/cas atomicos + fences LLVM
├── LowLevelTls.fdsl               # [NEW] buffers thread_local nativos LLVM
├── LowLevelCpuIntrinsic.fdsl      # [NEW] cpuid, xgetbv, rdtsc, arm64 mrs, riscv csrr/rdtime, pause, targetOs/targetArch
├── LowLevelSysLibc.fdsl           # [NEW] extern "C" libc/ucrt (malloc, calloc, realloc, free, stdio, string, stdlib)
├── LowLevelSysWin32.fdsl          # [NEW] extern "C" kernel32, ws2_32, advapi32, iphlpapi, setupapi, gdi32, user32, dxgi
├── LowLevelSysPosix.fdsl          # [NEW] extern "C" POSIX, pthread, dlfcn, sockets, statvfs, getifaddrs
└── LowLevelPolyglot.fdsl          # [NEW] Registro de toolchains, FFI dinamica real (LoadLibrary/dlopen + GetProcAddress/dlsym) e metadados ABI
```

> **Paridade entre Backends (`llvm`, `in`, `vmr`) sem Simulação**:
> No backend `llvm`, as operações de `LowLevelStdLib` baixam diretamente para instruções LLVM IR (`load`, `store`, `@llvm.memcpy`, `atomicrmw`, `asm`). Nos backends `in` e `vmr`, essas mesmas operações invocam funções reais de alocação/acesso nativo em `libfluxrt` (`flux_low_mem_alloc`, `flux_low_mem_free`, `flux_low_mem_peek_*`, `flux_low_mem_poke_*`, `flux_low_mem_copy`, `flux_low_mem_set`, `flux_low_mem_cmp`, `flux_low_dylib_*`), garantindo **RAM real e zero simulação em todos os backends**.

---

## 3. Decomposição Completa dos 533 Símbolos ABI

Contagem exata verificada em [`runtime/abi_baseline_symbols.txt`](../runtime/abi_baseline_symbols.txt):

| Fase | Domínio do Runtime | Prefixos / Módulos | Símbolos |
|---|---|---|---:|
| **Fase 3A** | Compiler-RT 128 bits | `__divti3`, `__modti3`, `__udivti3`, `__umodti3`, `__udivmodti4` | **5** |
| **Fase 5** | Core, Valor, Memória, Strings e Coleções | `flux_core`(2), `flux_panic`(1), `flux_runtime`(14), `flux_rt`(1), `flux_complex`(14), `flux_val`(12), `flux_is`(5), `flux_float`(2), `flux_cast`(1), `flux_extract`(1), `flux_get`(1), `flux_infer`(1), `flux_dataflow`(1), `flux_register`(1), `flux_report`(1), `flux_spy`(1), `flux_slice`(1), `flux_arena`(6), `flux_arc`(3), `flux_tls`(3), `flux_str`(11), `flux_list`(23), `flux_map`(11), `flux_hashmap`(2), `flux_set`(20), `flux_collection`(4), `flux_tensor`(4) | **147** |
| **Fase 6** | IO, Sistema Operacional, DateTime, Arch e Hardware Probe | `flux_std_io`(28), `flux_std_file`(9), `flux_std_os`(29), `flux_std_datetime`(56), `flux_std_hw`(9), `flux_arch`(1) | **132** |
| **Fase 7** | Intrínsecos da StdLib (Compressão, Rede, DB, Threads, DSL, Gfx, SIMD, Crypto) | `flux_std_char`(8), `flux_std_string`(7), `flux_std_format`(1), `flux_std_runtime`(11), `flux_std_get`(1), `flux_std_simd`(6), `flux_std_crypto`(1), `flux_std_compress`(32), `flux_std_decompress`(17), `flux_std_archive`(20), `flux_std_net`(27), `flux_std_db`(44), `flux_std_dsl`(21), `flux_std_channel`(10), `flux_std_thread`(24), `flux_std_gfx`(19) | **249** |
| **Total** | **`libfluxrt.a` 100% TheFlux** | **Paridade integral com baseline** | **533** |

---

## 4. Roadmap Granulado Faseado

### Pré-Requisito (Stage-0) — Conclusão das Fases 5 e 6 da Migração C → Rust

- [ ] **Rust Fase 5 — Reescrita da FVM v2 e Serviço Residente (`runtime/crates/fluxvm/`)**:
  - [ ] `bytecode.rs` & `loader.rs`: leitura zero-copy do cabeçalho `FLXB` v2, string pool, constant pool, funções e instruções `FvmInsnV2` (`#[repr(C)]`, 8 bytes fixos), com validação prévia de índices.
  - [ ] `engine.rs`: pilha plana de registradores, loop quente otimizado, divisão inteira Euclidiana (`DIV_I`), casts completos (`datetime`, `byte`, `nat`, `complex`, `float16`/`fp8`, etc.), captura de stdout/stderr e telemetria `spy`.
  - [ ] `intrinsics.rs`: despacho direto dos intrinsics via crate `fluxrt` (`rlib` + LTO fat).
  - [ ] `cache.rs`: cache LRU thread-safe (`RwLock`) validado por `(mtime, len)`.
  - [ ] `service/{mod.rs, windows.rs, posix.rs}`: protocolo binário `FVMI` v2, auto-detecção de serviço + `--local`, Windows SCM (`TheFluxFvmService`) + Named Pipe e Linux `systemd` (root e `--user`) + Unix Domain Socket.
  - [ ] Atualizar `scripts/build_tools.bat`, `scripts/build_tools.sh` e `scripts/cross_populate_wsl.sh` para compilar `fluxvm` via Cargo.
- [ ] **Rust Fase 6 — Cross-Compilação Multi-Arquitetura (`x86_64`, `aarch64`, `riscv64`) e Arquivamento do C**:
  - [ ] Compilar e validar `libfluxrt.a` e `fluxvm` em WSL2 para `x86_64`, `aarch64` e `riscv64` (incluindo validação QEMU).
  - [ ] Gerar e validar os 4 pacotes de distribuição (`windows.zip`, `x86_64_linux.tar.gz`, `aarch64_linux.tar.gz`, `riscv64_linux.tar.gz`).
  - [ ] Mover fontes C legados (`runtime/fvm/**`, `runtime/flux_service*`, `runtime/tests/test_libfluxrt.c`, `runtime/flux_input.c`, `runtime/flux_errors.h`, `runtime/include/flux/*.h`) para `Deprecated/`.
  - [ ] Adicionar `runtime/target/` ao `.gitignore`.

---

### Fase 0 — Fundação do Compilador: `--freestanding`, `--lib`, `--emit-obj` e Guarda No-Runtime

- [ ] **`src/main.flux`**:
  - [ ] Adicionar flags `--freestanding` (alias `--no-runtime`), `--lib`, `--emit-obj`, `--link-lib <name>`, `--link-dir <dir>`, `--link-obj <file>`, `--foreign-cc <lang>=<cmd>`.
  - [ ] Sanitizar extensões `.o`, `.obj`, `.a`, `.lib`, `.bc` em `output_path`.
  - [ ] Em `--emit-obj` / `--lib`, invocar `clang -c` (sem `-lfluxrt`) e empacotar `.a`/`.lib` via `llvm-ar rcs`.
- [ ] **`src/CompilerLib/backends/BackendCore.fdsl`**:
  - [ ] Passar `options` (`freestanding`, `lib_mode`, `emit_obj`, `foreign_objs`, `foreign_libs`) para `llvmCompileModuleWithOptions`.
- [ ] **`src/CompilerLib/backends/llvm/LlvmBackend.fdsl`**:
  - [ ] Em `freestanding == true`: suprimir o bloco fixo de ~170 `declare ... @flux_*`, `@.fmt_*`, `alloca [32 x i8]` e `@gv__sta`/`@gv__msg`.
  - [ ] Em `lib_mode == true`: omitir `define i32 @main(...)` e semear `llvmCollectReachableFunctions` a partir dos símbolos `export`.
- [ ] **`src/CompilerLib/semantic/SemanticCore.fdsl` & `DiagnosticCatalog.fdsl`**:
  - [ ] Adicionar `SEM016` (`FREESTANDING_RUNTIME_DEP`) proibindo constructos implícitos dependentes de `libfluxrt` em modo freestanding.
- [ ] **`scripts/verify_freestanding_ir.py`**:
  - [ ] Criar auditoria automatizada confirmando `0` refs `@flux_*` externas e ausência de `@main` em `.ll` freestanding.

---

### Fase 1 — Ponte ABI (`extern` / `export`) e Bindings do SO em `LowLevelStdLib`

- [ ] **Lexer, Parser e EBNF (`ScanIdentifiers.fdsl`, `ParseDecls.fdsl`, `ParseTypes.fdsl`, `docs/pt_BR/TheFlux.ebnf`, `docs/en/TheFlux.ebnf`)**:
  - [ ] Adicionar palavras-chave `extern`, `export`, `foreign`, `inline`, `repr` e tipos escalares `rawptr`, `int128`, `uint128`.
  - [ ] Suportar `extern "<abi>" [from "<lib>" | file "<path>"] contract (...)`, `export "<abi>" op ...`, variádico `...` e mapeamento opcional `op nomeFlux = "SimboloNativo"`.
  - [ ] Dispensar `CapitalizationChecker` (`SEM001`) em símbolos marcados `extern`/`export`.
- [ ] **FMIR (`FmirTypes.fdsl`, `FmirBuilder.fdsl`)**:
  - [ ] Preservar larguras exatas (`int8`..`int128`, `uint8`..`uint128`, `float32`, `float64`, `bool`, `rawptr`, `void`) em funções `extern`/`export`.
  - [ ] Registrar `extern_funcs` e metadados de linkagem no `fmir_module`.
- [ ] **Emissão C-ABI no `LlvmBackend.fdsl`**:
  - [ ] Emitir `declare <c_ret> @<c_sym>(<c_args>[, ...])` sob demanda para símbolos `extern`.
  - [ ] Emitir `define <c_ret> @<export_name>(<c_args>)` (sem `%flux.result` e sem `uf_`) para símbolos `export`.
  - [ ] Convenção interna rápida (sem `%flux.result`) entre funções internas de módulos `--freestanding`.
  - [ ] Avaliação em tempo de compilação (`lowCpuTargetOs()` / `lowCpuTargetArch()`) com eliminação de ramos mortos por `triple_str`.
- [ ] **Bindings de SO em `stdlib/LowLevelStdLib/`**:
  - [ ] Criar `LowLevelSysLibc.fdsl` (`ucrt`/`libc`).
  - [ ] Criar `LowLevelSysWin32.fdsl` (`kernel32`, `ws2_32`, `advapi32`, `iphlpapi`, `setupapi`, `gdi32`, `user32`, `dxgi`).
  - [ ] Criar `LowLevelSysPosix.fdsl` (`pthread`, `dl`, `time`, `stat`, `statvfs`, `getifaddrs`, `socket`).

---

### Fase 2 — `LowLevelStdLib` 100% Real (Zero Simulação), `unsafe`, Atômicos, TLS e `repr(C)`

- [ ] **Novos módulos em `stdlib/LowLevelStdLib/`**:
  - [ ] `LowLevelRawMem.fdsl`: `lowRawNull`, `lowRawIsNull`, `lowRawFromInt`, `lowRawToInt`, `lowRawOffset`, `lowRawLoadU8..Ptr`, `lowRawStoreU8..Ptr`, `lowRawStackAlloc`, `lowRawMemcpy`, `lowRawMemmove`, `lowRawMemset`, `lowRawMemcmp`, `lowRawCallPtr0..6`, `lowRawFnAddr`, `lowRawCStrLit`.
  - [ ] `LowLevelAtomics.fdsl`: `lowAtomicLoadI32/I64`, `lowAtomicStoreI32/I64`, `lowAtomicFetchAddI32/I64`, `lowAtomicCasI32/I64`, `lowFenceSeqCst`, `lowFenceAcqRel`.
  - [ ] `LowLevelTls.fdsl`: `lowTlsBufferPtr(slot, bytes)` baixando para `@__flux_tls_slot_N = internal thread_local global`.
- [ ] **Refatoração Anti-Simulação de `stdlib/LowLevelStdLib/`**:
  - [ ] `LowLevelMemoryAccess.fdsl`: substituir `map` simulado por RAM real (`lowMemoryInit` → alocação contígua zerada, `lowMemoryFree`, `lowMemoryPtr`, `Peek`/`Poke` reais).
  - [ ] `LowLevelBlockMemory.fdsl`: `Copy`/`Set`/`Compare`/`Clear`/`Dump` reais sobre `@llvm.memcpy`/`@llvm.memset`/`memcmp`.
  - [ ] `LowLevelBuffer.fdsl`: buffer contíguo real em RAM (`realloc` + `lowBufferFree`).
  - [ ] `LowLevelBitInspection.fdsl`, `LowLevelEndianness.fdsl`, `LowLevelShiftRotate.fdsl`: lowering direto para `@llvm.ctlz`/`@llvm.cttz`/`@llvm.ctpop`/`@llvm.bswap`/`@llvm.fshl`/`@llvm.fshr`.
  - [ ] Atualizar os 3 exemplos canônicos (`LowLevelMemoryAccessContract`, `LowLevelBlockMemoryContract`, `LowLevelBufferContract`) para memória real com liberação explícita.
- [ ] **Guarda Estática `unsafe` (`FmirBuilder.fdsl`, `SemanticCore.fdsl`, `OwnershipChecker.fdsl`)**:
  - [ ] Emitir `SEM017` (`UNSAFE_REQUIRED`) para chamadas a `LowLevelRawMem`, `LowLevelAtomics`, `LowLevelCpuIntrinsic` privilegiados, `extern` e `inline`/`foreign` fora de `unsafe { ... }`.
- [ ] **Fase 2B — Structs C-ABI (`repr(C) struct`)**:
  - [ ] Implementar `repr(C) struct (Nome) { ... }` com alinhamento/padding ABI C, `lowSizeOf(T)` e `lowOffsetOf(T, field)` em tempo de compilação no `LlvmBackend`.

---

### Fase 3A — Intrínsecos de Hardware (`LowLevelCpuIntrinsic`), Inline ASM Real e Builtins `i128` (5 símbolos)

- [ ] **`stdlib/LowLevelStdLib/LowLevelCpuIntrinsic.fdsl`**:
  - [ ] `x86_64`: `lowCpuCpuid`, `lowCpuXgetbv`, `lowCpuRdtsc`.
  - [ ] `aarch64`: `lowCpuArm64ReadCntvct`, `lowCpuArm64GetAuxval`.
  - [ ] `riscv64`: `lowCpuRiscvReadTime`, `lowCpuRiscvGetAuxval`.
  - [ ] Portáveis: `lowCpuPause`, `lowCpuFmaF64`, `lowCpuSqrtF64`, `lowCpuTargetOs`, `lowCpuTargetArch`.
- [ ] **Inline Assembly Real de Hardware (`ParseStmts.fdsl`, `FmirBuilder.fdsl`, `LlvmBackend.fdsl`)**:
  - [ ] Bloco `inline "asm" (template: ..., constraints: ..., inputs: (...), outputs: (...))` dentro de `unsafe`, baixado diretamente para LLVM IR `call ... asm sideeffect ...` (suportando dialeto Intel/AT&T e seleção por arquitetura).
- [ ] **`runtime_flux/compiler_rt/Int128Builtins.fdsl` (5 símbolos ABI)**:
  - [ ] Implementar em TheFlux freestanding puro: `__udivmodti4`, `__udivti3`, `__umodti3`, `__divti3`, `__modti3`.

---

### Fase 3B — Integração Poliglota Real: External & Inline para Qualquer Linguagem do Sistema

- [ ] **Formas de Integração na Gramática e Parser**:
  - [ ] `extern "<lang>" from "<lib>" contract (...)` com adaptação de ABI: `"C"`, `"Rust"`, `"Zig"`, `"Pascal"`, `"Fortran"` (`bind(C)` + `"Fortran77"` trailing `_` & by-ref), `"ASM"`, `"stdcall"`, `"win64"`, `"sysv"`.
  - [ ] `extern "<lang>" file "<caminho>" contract (...)` para compilação automática de fontes externos (`.c`, `.cpp`, `.rs`, `.zig`, `.pas`, `.f90`/`.f`, `.asm`/`.s`, etc.).
  - [ ] `foreign "<lang>" { ... }` para unidades inline no nível de módulo.
  - [ ] `inline "<lang>" (...) as <tipo> { ... }` dentro de `unsafe` (encapsulado automaticamente em `__flux_inline_<lang>_<hash>`).
- [ ] **`stdlib/LowLevelStdLib/LowLevelPolyglot.fdsl`**:
  - [ ] FFI dinâmica real em runtime: `lowDylibOpen`, `lowDylibSymbol`, `lowDylibClose`, `lowDylibLastError`.
  - [ ] Introspecção das toolchains instaladas no sistema.
- [ ] **`src/CompilerLib/polyglot/PolyglotToolchain.fdsl` & `ForeignUnitExtractor.fdsl`**:
  - [ ] Detecção automática via PATH: `c` (`clang`/`gcc`/`cl`), `cpp` (`clang++`/`g++`/`cl`), `rust` (`rustc`/`cargo`), `zig` (`zig`), `pascal` (`fpc`), `fortran` (`flang`/`gfortran`), `asm` (`clang`/`nasm`/`as`).
  - [ ] Suporte extensível para **qualquer outra linguagem** (`go`, `nim`, `odin`, `d`/`ldc2`, `ada`/`gnat`, `swift`, etc.) via `polyglot.toml` ou `--foreign-cc <lang>=<template>`.
  - [ ] Cache incremental por SHA-256 em `build/intermediates/polyglot/`.
  - [ ] Emissão `.bc` (LLVM Bitcode) com **Cross-Language LTO** para Clang/Rustc/Zig/Flang; `.o`/`.a` para GCC/FPC/GFortran/NASM.
  - [ ] Execução real em `--target in` e `--target vmr` via compilação para `.dll`/`.so` em cache + `lowDylibOpen`/`lowDylibSymbol`.
  - [ ] Comando `fluxbuilder --polyglot-probe` listando toolchains detectadas no sistema.
  - [ ] Diagnósticos rígidos `POLY001` (toolchain ausente), `POLY002` (erro do compilador nativo), `POLY003` (alvo incompatível) — **nunca simulação**.

---

### Fase 4 — Consolidação da `LowLevelStdLib` Real em Todos os Backends

- [ ] Adicionar os 8 helpers nativos de suporte na `libfluxrt` Stage-0 (`flux_low_mem_*` + `flux_low_dylib_*`) para execução real (zero simulação) nos backends `in` e `vmr`.
- [ ] Validar todos os 9 exemplos canônicos `ExampleOfUseLowLevelStdLib_*` em `in`, `vmr` e `llvm` com paridade byte a byte.

---

### Fase 5 — Runtime Core, Memória, Strings e Coleções em TheFlux (147 símbolos)

- [ ] `runtime_flux/RuntimeFluxRoot.fdsl` (manifesto `--lib --freestanding`).
- [ ] `runtime_flux/core/`: `Init.fdsl`, `Panic.fdsl`, `Value.fdsl`, `Complex.fdsl` (`60` símbolos).
- [ ] `runtime_flux/memory/`: `Arena.fdsl`, `Arc.fdsl`, `Probe.fdsl` (`VirtualQuery`/`msync` + TLS MRU), `Tls.fdsl` (`12` símbolos).
- [ ] `runtime_flux/strings/`: `StrFast.fdsl`, `Utf8Cursor.fdsl` (`11` símbolos).
- [ ] `runtime_flux/collections/`: `List.fdsl`, `Map.fdsl`, `Set.fdsl`, `Tensor.fdsl` (`64` símbolos).
- [ ] Validar `147/147` símbolos + `0` refs `@flux_*` externos + testes ABI.

---

### Fase 6 — IO, Sistema Operacional, DateTime, Arch e Hardware Probe em TheFlux (132 símbolos)

- [ ] `runtime_flux/io/`: `Console.fdsl`, `File.fdsl`, `Dir.fdsl` (`37` símbolos).
- [ ] `runtime_flux/sys/Process.fdsl` & `Os.fdsl` (`29` símbolos, incluindo `cmd.exe /S /C "<cmd>"` no Windows).
- [ ] `runtime_flux/sys/DateTime.fdsl` (`56` símbolos, incluindo relógio monotônico direto via `QueryPerformanceCounter`/`clock_gettime(CLOCK_MONOTONIC)`).
- [ ] `runtime_flux/sys/Arch.fdsl` & `HwProbe.fdsl` (`10` símbolos: CPUID/XGETBV/getauxval, RAM, discos, USB, rede, GPU+VRAM via DXGI COM vtable no Windows e NVML/DRM no Linux).
- [ ] Validar `284/533` símbolos acumulados + `ExampleOfHardwareDetection.flux` e `DateTimeMonotonicContract`.

---

### Fase 7 — Intrínsecos da StdLib em TheFlux (249 símbolos)

- [ ] **Onda 7A (`35` símbolos)**: `CharStr.fdsl`, `RuntimeInfo.fdsl`, `Simd.fdsl`, `Crypto.fdsl` (CRC32/MD5/SHA-1/SHA-256/SHA-512).
- [ ] **Onda 7B (`69` símbolos)**: `Compress.fdsl` (49) e `Archive.fdsl` (20 — TAR/ZIP).
- [ ] **Onda 7C (`92` símbolos)**: `Net.fdsl` (27), `Db.fdsl` (44), `Dsl.fdsl` (21).
- [ ] **Onda 7D (`53` símbolos)**: `Thread.fdsl` (24), `Channel.fdsl` (10), `Gfx.fdsl` (19 — framebuffer RGBA + Win32 GDI real).
- [ ] Validar **533/533 símbolos ABI** via `python scripts/verify_abi_symbols.py lib/libfluxrt_flux.a`.

---

### Fase 8 — `fluxvm` v2 e Serviços Windows/Linux 100% em TheFlux

- [ ] `src/tools/fluxvm/FvmEngine.fdsl`: loader zero-copy `FLXB` v2 + loop registrador + `DIV_I` Euclidiano + todos os casts.
- [ ] `src/tools/fluxvm/FvmCache.fdsl` & `FvmIpc.fdsl`: cache LRU + protocolo `FVMI` v2.
- [ ] `src/tools/fluxvm/FvmServiceWin.fdsl`, `FvmServiceLinux.fdsl` & `fluxvm.flux`: Windows SCM + Named Pipe, Linux `systemd` (root/`--user`) + UDS, auto-detecção de serviço + `--local`.
- [ ] Compilar `bin/fluxvm.exe` e `distrib/<arch>/bin/fluxvm` diretamente com `fluxc --target llvm`.

---

### Fase 9 — Cutover Multi-Arquitetura (`x86_64`, `aarch64`, `riscv64`), Fixpoint e Deprecação

- [ ] Atualizar `scripts/build_runtime.bat` e `scripts/build_runtime.sh` para compilar `runtime_flux/` em `libfluxrt.a` (com flag de emergência `--seed-rust`).
- [ ] Certificar fixpoint determinístico (`SHA-256(stage2.ll) == SHA-256(stage3.ll)`) com 0 bytes de divergência linkando contra `libfluxrt.a` 100% TheFlux.
- [ ] Cross-compilar e validar pacotes finais (`x86_64` Windows/Linux, `aarch64` Linux + QEMU, `riscv64` Linux + QEMU).
- [ ] Arquivar `runtime/crates/` em `Deprecated/runtime_rust/` após 100% de aprovação nas suítes `CA`, `NR` e `SA`.
- [ ] Atualizar `docs/pt_BR/TheFlux.ebnf`, `docs/en/TheFlux.ebnf` e Release Notes.

---

## 5. Checklist de Verificação por Marco

1. **IR Freestanding**: `python scripts/verify_freestanding_ir.py <arquivo.ll>` (`0` refs `@flux_*` externas e `0` `@main`).
2. **Paridade ABI**: `python scripts/verify_abi_symbols.py lib/libfluxrt_flux.a` (`533/533` símbolos via `llvm-nm`).
3. **Suite ABI, Zero-Simulação & Poliglota**: testes de memória real (`LowLevelStdLib`), `i128`, `cpuid`/`xgetbv`, `repr(C)`, DXGI/NVML e blocos `extern`/`foreign`/`inline` (incluindo `POLY001` para toolchains ausentes).
4. **Validação Manual de Release**: `bootstrap.bat`/`bootstrap.py` (`stage2.ll == stage3.ll`) e `examples/01_compliance_all.py` (`--ca`, `--nr`, `--sa`).
