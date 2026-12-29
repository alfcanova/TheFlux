# TheFlux — Ordem de Execução dos Marcos (1.1.0 → 1.2.0 → 1.3.0)

> **Data**: 2026-12-29 | **Referência técnica detalhada**: [`docs/TODO.md`](TODO.md)

Este documento define a sequência oficial aprovada para concluir a transição para Rust, eliminar todas as simulações/stubs das bibliotecas padrão e alcançar o runtime e a VM 100% self-hosted em TheFlux.

---

## Marco 1 — Fechamento da Fase 6 (Base `1.1.0` 100% Rust, sem empacotar `distrib/`)

- [x] Mover os arquivos C/H legados remanescentes de `runtime/` para `Deprecated/`:
  - `runtime/fvm/*` (`fvm_engine_v2.c`, `fvm_intrinsics.c`, `fvm_loader_v2.c`, `fvm_main.c`, `fvm_bytecode_v2.h`, `fvm_internal.h`)
  - `runtime/flux_service.c`, `runtime/flux_service_posix.c`, `runtime/flux_service.h`
  - `runtime/flux_input.c`, `runtime/flux_errors.h`
  - `runtime/tests/test_libfluxrt.c`
  - `runtime/include/flux/*.h`
- [x] Confirmar builds Rust Windows e Linux (`x86_64`, `aarch64`, `riscv64`) sem dependência de fontes C.
- *(Nota: a geração dos arquivos compactados de `distrib/` fica adiada conforme definição do marco.)*

---

## Marco 2 — `LowLevelStdLib` 100% Real (`1.2.0` — Parte 1)

- [ ] Implementar as primitivas mínimas no compilador (`fluxc`) mantendo o runtime Rust `1.1.0` como base:
  - Ponte `extern "<abi>"` (FFI C, variádicos, `rawptr`, `repr(C) struct`, eliminação de ramos mortos por `targetOs`/`targetArch`).
  - Guarda estática `unsafe` (`SEM017`) para acesso bruto à memória, atômicos, intrínsecos de CPU e chamadas externas.
  - Lowering direto no `LlvmBackend.fdsl` (`load`/`store`, `offset`, `@llvm.memcpy`/`memmove`/`memset`, `atomicrmw`/`cmpxchg`, `thread_local`, `@llvm.ctlz`/`cttz`/`ctpop`/`bswap`, `inline "asm"` e `LowLevelCpuIntrinsic`).
  - Helpers nativos temporários na `libfluxrt` Rust (`flux_low_mem_*`, `flux_low_dylib_*`) para paridade real (zero simulação) também em `--target in` e `--target vmr`.
- [ ] Consolidar e refatorar `stdlib/LowLevelStdLib/` (removendo toda simulação em `map`):
  - `LowLevelRawMem`, `LowLevelMemoryAccess`, `LowLevelBlockMemory`, `LowLevelBuffer`, `LowLevelAtomics`, `LowLevelTls`, `LowLevelCpuIntrinsic`, `LowLevelSysLibc`, `LowLevelSysWin32`, `LowLevelSysPosix`, `LowLevelPolyglot`.
- [ ] Implementar integração poliglota real (`extern`/`foreign`/`inline` para C, C++, Rust, Zig, Pascal, Fortran, ASM e toolchains configuráveis).

---

## Marco 3 — Todas as Outras StdLibs 100% Reais (`1.2.0` — Parte 2)

Implementar preferencialmente em `.fdsl` sobre a `LowLevelStdLib` real (reaproveitamento direto para a `1.3.0`):

- [ ] **`HashStdLib`** (`HashCrypto.fdsl`): substituir os loops aritméticos artesanais por implementações criptográficas reais (SHA-256, SHA-224, SHA-384, SHA-512, MD5, SHA-1, SHA-3, BLAKE2s, BLAKE3, RIPEMD-160, Ascon).
- [ ] **`NetStdLib`**: substituir os stubs de `net.rs` por sockets/TCP/UDP/DNS/HTTP reais via `LowLevelSysWin32` (`ws2_32`) e `LowLevelSysPosix` (`socket`/`getaddrinfo`).
- [ ] **`StructStdLib`** (`StructMemory.fdsl`): substituir tamanhos/offsets hardcoded por cálculo real (`repr(C)` / `lowSizeOf` / `lowOffsetOf`).
- [ ] **`RuntimeStdLib`** (`RuntimeMemory.fdsl`): substituir os valores fixos (`1_048_576` / `16_777_216`) por leitura real de memória alocada / heap do processo.
- [ ] **`DslStdLib`**: substituir lexer/AST/executor/assembler hardcoded por motor real e integração poliglota / `inline "asm"`.
- [ ] **`GfxStdLib` (`GfxInput.fdsl`) & `GuiStdLib`**: conectar entrada real de teclado/mouse do SO e eventos nativos.
- [ ] **`NativeGfxStdLib` (Linux)**: implementar backend gráfico real para Linux (X11/Wayland) substituindo o stub headless atual.

---

## Marco 4 — Release `1.2.0`

- [ ] Atualizar versão do compilador, ferramentas e documentação para **`1.2.0`**.
- [ ] Gerar `ReleaseNotes_1.2.0.md` em `docs/pt_BR` e `docs/en`.
- [ ] Executar bootstrap e suítes completas de compliance (`ALL`, `WAST`, `WASMER`) e atualizar baselines.
- [ ] **Commit local e push remoto** da versão `1.2.0`.

---

## Marco 5 — Runtime e VM 100% em `.flux` (`1.3.0`)

- [ ] Adicionar ao compilador `--freestanding` (`SEM016`), `--lib`, `--emit-obj`, `export "<abi>"` (sem `uf_` e sem `%flux.result`) e builtins `i128` (`__divti3..__udivmodti4`).
- [ ] Portar todos os **533 símbolos ABI** de `libfluxrt.a` para `runtime_flux/` em `.fdsl` sobre a `LowLevelStdLib` real.
- [ ] Portar o motor `fluxvm` v2 e os serviços Windows SCM / Linux `systemd` para `.flux`/`.fdsl`.
- [ ] Certificar fixpoint determinístico (`SHA-256(stage2.ll) == SHA-256(stage3.ll)`) nas arquiteturas `x86_64`, `aarch64` e `riscv64`.
- [ ] Arquivar o runtime Rust (`runtime/crates/`) em `Deprecated/runtime_rust/`.

---

## Marco 6 — Release `1.3.0`

- [ ] Atualizar versão para **`1.3.0`** e gerar `ReleaseNotes_1.3.0.md` (`pt_BR` e `en`).
- [ ] Validar bootstrap, compliance 100% e empacotamento final multi-arquitetura.
- [ ] **Commit local e push remoto** da versão `1.3.0`.
