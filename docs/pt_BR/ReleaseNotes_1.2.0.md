# TheFlux v1.2.0 Notas de Lançamento (Release Notes)

> **Data de Lançamento**: Dezembro de 2026  
> **Versão**: `1.2.0` — *Runtime & VM v2 100% em Rust, `LowLevelStdLib` Real em RAM, Interoperabilidade Poliglota (11 Linguagens), StdLibs Reais e 100% Compliance*  
> **Status**: Estável / Zero Simulação (Baseline Stage-0 Rust para transição do Runtime em `.flux` na v1.3.0)  
> **Licença**: GNU General Public License v3.0 (GPL-3.0)  
> **ABI Consolidada do Runtime**: `627` símbolos exportados em [`runtime/abi_baseline_symbols.txt`](file:///D:/Projetos/TheFlux/runtime/abi_baseline_symbols.txt)  
> **Conformidade W3C WebAssembly (`.wast`)**: **486 / 486 arquivos** (**138.599 / 138.599 diretivas W3C = 100,00%** — WA-1.0 `73/73`, WA-2.0 `148/148`, WA-3.0 `265/265`)  
> **Conformidade Multi-Backend Interna (`ALL`)**: **2.342 / 2.342 programas** (**23.420 / 23.420 sub-checks verdes = 100,00%** — CA `396/396`, NR `205/205`, SA `1.741/1.741`)  
> **Paridade Externa WebAssembly (`WASMER`)**: **2.342 / 2.342 programas verdes = 100,00%** (`347/347` WASI puros `✅` em CA + `205/205` NR + `1.741/1.741` SA)

---

## 🌟 1. Resumo Executivo: Consolidação da Versão 1.2.0

A versão **1.2.0** marca a conclusão integral da migração da infraestrutura nativa para **Rust**, a eliminação de toda simulação nas camadas de baixo nível e nas bibliotecas padrão, e a introdução de **interoperabilidade poliglota nativa** no compilador **TheFlux**:

1. **Migração Integral do Runtime e VM v2 para Rust (`libfluxrt` & `fluxvm`)**:
   - Todo o runtime modular (`fluxrt`) e o motor de bytecode binário FVM v2 (`fluxvm`) passam a residir no workspace Rust em [`runtime/Cargo.toml`](file:///D:/Projetos/TheFlux/runtime/Cargo.toml), enquanto os arquivos legados em C/H e da VM em C foram arquivados em [`Deprecated/runtime/`](file:///D:/Projetos/TheFlux/Deprecated/runtime/).
   - Cobertura completa de **627 símbolos ABI** registrados em [`runtime/abi_baseline_symbols.txt`](file:///D:/Projetos/TheFlux/runtime/abi_baseline_symbols.txt), com suíte dedicada de testes ABI ([`fluxrt-abi-tests`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt-abi-tests/Cargo.toml)) e suporte cross-platform para Windows e Linux (`x86_64`, `aarch64` e `riscv64`), incluindo detecção real de CPU/ISA/RAM/GPU VRAM ([`hw_probe.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/sys/hw_probe.rs), [`OsHardware.fdsl`](file:///D:/Projetos/TheFlux/stdlib/OsStdLib/OsHardware.fdsl), [`ExampleOfHardwareDetection.flux`](file:///D:/Projetos/TheFlux/examples/Canon/ExampleOfHardwareDetection.flux)).
2. **`LowLevelStdLib` 100% Real (Zero Simulação), `unsafe`, `repr(C)` & `extern`**:
   - Remoção definitiva da simulação por `map` que existia em `LowLevelMemoryAccess`, `LowLevelBlockMemory` e `LowLevelBuffer`.
   - Consolidação de **18 módulos reais** em [`stdlib/LowLevelStdLib/`](file:///D:/Projetos/TheFlux/stdlib/LowLevelStdLib/LowLevelStdLib.fdsl), integrando alocação não-gerenciada, cargas/armazenamentos brutos, atômicos de hardware, armazenamento local por thread (TLS), intrínsecos de CPU (`CPUID`, `XGETBV`, `RDTSC`, `MRS`/`CSR`), dispatch FFI dinâmico e bindings de sistema (`SysLibc`, `SysPosix`, `SysWin32`) via [`low.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/low.rs) e [`low_ext.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/low_ext.rs).
   - Enforcement estático de blocos `unsafe { ... }` (`SEM017`), suporte a structs `repr(C)` com layout calculado pelo compilador e bloqueio explícito em alvos WebAssembly para instruções físicas de CPU (`SEM018`) e chamadas de ABI do host (`SEM019`).
3. **Motor Poliglota Nativo (11 Linguagens + Sonda `fluxbuilder --polyglot-probe`)**:
   - Novos módulos [`ForeignUnitExtractor.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/polyglot/ForeignUnitExtractor.fdsl) e [`PolyglotToolchain.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/polyglot/PolyglotToolchain.fdsl) em [`src/CompilerLib/polyglot/`](file:///D:/Projetos/TheFlux/src/CompilerLib/polyglot/), suportando compilação real via toolchains do sistema para **C, C++, Rust, Zig, Pascal, Fortran, NASM, ASM, Go, CUDA e Python** (diagnósticos explícitos `POLY001`/`POLY002`/`POLY003` quando uma toolchain estiver ausente ou incompatível).
   - Expansão da suíte canônica com **+16 novos exemplos** (de `380` para **`396`** em [`examples/Canon/`](file:///D:/Projetos/TheFlux/examples/Canon/)), cobrindo blocos estrangeiros/externos nas 11 linguagens e contratos reais de baixo nível.
4. **Substituição de Stubs nas StdLibs de Alto Nível (Marco 3)**:
   - Implementações reais em [`HashStdLib`](file:///D:/Projetos/TheFlux/stdlib/HashStdLib/HashStdLib.fdsl) (MD2/MD4/MD5/SHA-1/SHA-2/RIPEMD/SHA-3/Keccak/BLAKE2/BLAKE3/Ascon), [`NetStdLib`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/net.rs) (sockets TCP/UDP/DNS/HTTP reais), [`StructStdLib`](file:///D:/Projetos/TheFlux/stdlib/StructStdLib/StructMemory.fdsl) (tamanhos, alinhamentos e offsets reais via `stdStructMetaPacked`), [`RuntimeStdLib`](file:///D:/Projetos/TheFlux/stdlib/RuntimeStdLib/RuntimeMemory.fdsl), [`DslStdLib`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/dsl.rs), [`GfxStdLib`](file:///D:/Projetos/TheFlux/stdlib/GfxStdLib/GfxInput.fdsl)/[`GuiStdLib`](file:///D:/Projetos/TheFlux/stdlib/GuiStdLib/GuiState.fdsl) e [`NativeGfxStdLib`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/gfx.rs) (Win32 GDI + SoftCanvas no Windows e X11 via `libX11.so.6` + SoftCanvas framebuffer headless no Linux/POSIX).
5. **Infraestrutura Tri-Estado de Compliance (`🟦 Não Habilitado`) & Toolchain `1.2.0`**:
   - Novo status `🟦` nas auditorias ([`compliance_common.py`](file:///D:/Projetos/TheFlux/examples/compliance_common.py), [`00_compliance_wast.py`](file:///D:/Projetos/TheFlux/examples/00_compliance_wast.py), [`01_compliance_all.py`](file:///D:/Projetos/TheFlux/examples/01_compliance_all.py), [`02_compliance_wasmer.py`](file:///D:/Projetos/TheFlux/examples/02_compliance_wasmer.py)) com progresso numerado `[atual/total]` no console e seções dedicadas no relatório.
   - Versão unificada para `1.2.0` no compilador, runtime Rust e nas **7 ferramentas CLI** (`fluxbuilder`, `fluxfmt`, `fluxlinter`, `fluxlsp`, `fluxvm`, `fluxwas`, `fluxwast`).

```mermaid
flowchart TD
    subgraph Polyglot["Interoperabilidade Poliglota Nativa (11 Linguagens)"]
        P_Src["extern / foreign / inline / polyglot.toml"] --> P_Extract["ForeignUnitExtractor.fdsl"]
        P_Extract --> P_Tool["PolyglotToolchain.fdsl (clang, clang++, rustc, zig, fpc, flang, nasm, go, nvcc, python)"]
    end

    subgraph CoreV12["Nucleo Rust + LowLevelStdLib Real (v1.2.0)"]
        LL["stdlib/LowLevelStdLib/ (18 modulos reais, zero map)"] --> LLVM["LlvmBackend + WasSharedLowLevel"]
        P_Tool --> LLVM
        LLVM --> RT["runtime/crates/fluxrt (627 simbolos ABI)"]
        LLVM --> VM["runtime/crates/fluxvm (FVM v2 FLXB)"]
    end

    subgraph Cert["Certificacao 100% Multi-Suite"]
        RT --> ALL["ALL: 2.342/2.342 programas (CA 396, NR 205, SA 1.741)"]
        VM --> ALL
        LLVM --> WAST["WAST W3C: 486/486 arquivos (138.599 asserts)"]
        LLVM --> WASMER["WASMER: 2.342/2.342 programas (347/347 WASI puros)"]
    end
```

---

## 🔧 2. Detalhamento Técnico das Evoluções

### 2.1 Workspace Rust (`fluxrt`, `fluxvm` v2, `fluxrt-abi-tests`)

- **Runtime `fluxrt` em [`runtime/crates/fluxrt/src/`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/lib.rs)**:
  - Coleções nativas (`list.rs`, `map.rs`, `set.rs`, `tensor.rs`), gerenciamento de memória (`arc.rs`, `arena.rs`, `probe.rs`), strings (`strings/`), I/O (`console.rs`, `dir.rs`, `file.rs`), núcleo de valores e pânico (`core/`), além dos novos módulos de baixo nível (`low.rs`, `low_ext.rs`).
  - Sonda de hardware e plataforma (`sys/arch.rs`, `sys/hw_probe.rs`, `sys/process.rs`, `sys/time.rs`) com suporte multi-target em [`scripts/`](file:///D:/Projetos/TheFlux/scripts/cross_populate_wsl.sh) para `x86_64`, `aarch64` e `riscv64`.
- **Máquina Virtual `fluxvm` v2 em [`runtime/crates/fluxvm/src/`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs)**:
  - Carregador binário `FLXB v2` (`loader.rs`), motor de execução e cache (`engine.rs`, `cache.rs`), tabela completa de intrínsecos (`intrinsics.rs`, `intrinsics_table.rs`) e suporte residente a serviço Windows / daemon POSIX (`service/windows.rs`, `service/posix.rs`).
- **Suíte de Testes ABI ([`runtime/crates/fluxrt-abi-tests/`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt-abi-tests/src/lib.rs))**:
  - Verificação automatizada via `cargo test` dos contratos ABI e das novas primitivas estendidas em [`m2_low_ext_tests.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt-abi-tests/src/m2_low_ext_tests.rs).

### 2.2 `LowLevelStdLib` Real, `unsafe`, `repr(C)` e Diagnósticos Semânticos

- **Substituição Integral de Simulação por Memória Real**:
  - Todos os 18 arquivos de [`stdlib/LowLevelStdLib/`](file:///D:/Projetos/TheFlux/stdlib/LowLevelStdLib/LowLevelStdLib.fdsl) (`LowLevelRawMem.fdsl`, `LowLevelAtomics.fdsl`, `LowLevelTls.fdsl`, `LowLevelCpuIntrinsic.fdsl`, `LowLevelPolyglot.fdsl`, `LowLevelSysLibc.fdsl`, `LowLevelSysPosix.fdsl`, `LowLevelSysWin32.fdsl`, `LowLevelMemoryAccess.fdsl`, `LowLevelBlockMemory.fdsl`, `LowLevelBuffer.fdsl`, `LowLevelAlignment.fdsl`, `LowLevelBitInspection.fdsl`, `LowLevelBitwise.fdsl`, `LowLevelConstants.fdsl`, `LowLevelEndianness.fdsl`, `LowLevelShiftRotate.fdsl`) operam diretamente sobre endereços reais em RAM / operações nativas via backend LLVM e bridges [`WasSharedLowLevel.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/was/WasSharedLowLevel.fdsl) (para escopo seguro em Wasm) e `fluxrt`.
- **Novos Códigos Diagnósticos em [`DiagnosticCatalog.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/semantic/DiagnosticCatalog.fdsl)**:
  - `SEM017 [UNSAFE_REQUIRED]`: Exige bloco explícito `unsafe { ... }` para primitivas de memória bruta, atômicos, TLS e FFI/ASM ([`ExampleOfError_SEM017_UnsafeRequired.flux`](file:///D:/Projetos/TheFlux/examples/Canon/ExampleOfError_SEM017_UnsafeRequired.flux)).
  - `SEM018 [WASM_UNSUPPORTED_HW_OP]`: Bloqueia com mensagem clara instruções físicas de CPU (`inline "asm"`, `CPUID`, `XGETBV`, `RDTSC`, `MRS`/`CSR`) quando compiladas para WebAssembly (`wat-*`/`was-*`).
  - `SEM019 [WASM_UNSUPPORTED_HOST_ABI]`: Bloqueia chamadas nativas ao SO host (Win32/POSIX/`dylib`/`extern`) no sandbox WebAssembly.
  - `POLY001 [POLYGLOT_TOOLCHAIN_MISSING]`, `POLY002 [POLYGLOT_COMPILE_ERROR]`, `POLY003 [FOREIGN_UNSUPPORTED_TARGET]`: Diagnósticos dedicados à cadeia poliglota.

### 2.3 Integração Poliglota Nativa & Novos Exemplos Canônicos

- **11 Linguagens Normalizadas em [`PolyglotToolchain.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/polyglot/PolyglotToolchain.fdsl)**:
  - `c`, `cpp`, `rust`, `zig`, `pascal`, `fortran`, `nasm`, `asm`, `go`, `cuda`, `python`.
  - Sonda oficial do sistema via `fluxbuilder --polyglot-probe` e descoberta configurável por `--foreign-cc` / `polyglot.toml`.
- **16 Novos Exemplos Adicionados à Suíte Canônica ([`examples/Canon/`](file:///D:/Projetos/TheFlux/examples/Canon/))**:
  - `ExampleOfError_SEM017_UnsafeRequired.flux`, `ExampleOfLowLevelFfiAndStructs.flux`
  - Poliglotas (9): `ExampleOfPolyglotAsm.flux`, `ExampleOfPolyglotCuda.flux`, `ExampleOfPolyglotExternalFile.flux` (+ [`poly_external_helper.c`](file:///D:/Projetos/TheFlux/examples/Canon/poly_external_helper.c)), `ExampleOfPolyglotFortran.flux`, `ExampleOfPolyglotGo.flux`, `ExampleOfPolyglotIntegration.flux`, `ExampleOfPolyglotNasm.flux`, `ExampleOfPolyglotPascal.flux`, `ExampleOfPolyglotPython.flux`
  - Contratos `LowLevelStdLib` (5): `ExampleOfUseLowLevelStdLib_LowLevelRawMemContract.flux`, `LowLevelAtomicsContract.flux`, `LowLevelTlsContract.flux`, `LowLevelCpuIntrinsicContract.flux`, `LowLevelPolyglotContract.flux`

### 2.4 StdLibs de Alto Nível Reais & Toolchain Unificada `1.2.0`

- **StdLibs Reais**: Criptografia/hashing em [`HashCryptoSha.fdsl`](file:///D:/Projetos/TheFlux/stdlib/HashStdLib/HashCryptoSha.fdsl) + [`HashCryptoModern.fdsl`](file:///D:/Projetos/TheFlux/stdlib/HashStdLib/HashCryptoModern.fdsl); rede real TCP/UDP/DNS/HTTP em [`net.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/net.rs); introspecção e layout real de structs em [`StructMemory.fdsl`](file:///D:/Projetos/TheFlux/stdlib/StructStdLib/StructMemory.fdsl); runtime memory queries em [`RuntimeMemory.fdsl`](file:///D:/Projetos/TheFlux/stdlib/RuntimeStdLib/RuntimeMemory.fdsl); engine DSL + ThreadStdLib em [`dsl.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/dsl.rs); eventos reais em `GfxInput`/`GuiStdLib` e backend gráfico Win32 GDI + X11/SoftCanvas em [`gfx.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/gfx.rs).
- **Ferramentas & Compilador Sincronizados em `1.2.0`**:
  - [`src/version.md`](file:///D:/Projetos/TheFlux/src/version.md), [`src/main.flux`](file:///D:/Projetos/TheFlux/src/main.flux), [`InterpBackend.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/interp/InterpBackend.fdsl), [`StdLibBridge.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/interp/StdLibBridge.fdsl), [`WasSharedStdlib.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/was/WasSharedStdlib.fdsl), [`runtime/Cargo.toml`](file:///D:/Projetos/TheFlux/runtime/Cargo.toml), [`runtime.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxrt/src/intrinsics/runtime.rs), [`intrinsics.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/intrinsics.rs), [`main.rs`](file:///D:/Projetos/TheFlux/runtime/crates/fluxvm/src/main.rs) (`fluxvm`) e todas as ferramentas em `src/tools/*`: `fluxbuilder`, `fluxfmt`, `fluxlinter`, `fluxlsp`, `fluxvm`, `fluxwas` e `fluxwast` (esta última alinhada de `1.0.0` para `1.2.0`).

---

## 📊 3. Matriz de Conformidade Certificada (100% Verde)

> **Convenção `🟦` (Não Habilitado)**: Verificações estruturalmente inaplicáveis ao alvo (ex.: `POLY003`/`SEM018`/`SEM019` em WebAssembly ou `HOST_ABI_UNSUPPORTED` em executores WASI standalone) são reportadas explicitamente em seção própria como `🟦`, contabilizadas separadamente dos aprovados (`✅`) e das falhas (`❌`), garantindo **0 regressões** e **0 erros**.

### 3.1 Suítes Oficiais W3C WebAssembly Test Script (`compliance_WAST_ALL01.md`)

| Suíte W3C | Arquivos `.wast` | Módulos + Roundtrip (`mod`/`rt`) | Rejeições (`mal` / `inv`) | Linkagem (`lnk`) | Execução & Asserções (`exec`) | Total de Diretivas (`asserts`) | Status |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **WA-1.0** (`vendor/wa-1.0/test/core/`) | **73 / 73** | `780` / `780` | `1.091` / `989` | `105` | `16.305` | **19.270 / 19.270** (`100.00%`) | ✅ |
| **WA-2.0** (`vendor/wa-2.0/test/core/`) | **148 / 148** | `1.599` / `1.599` | `1.810` / `2.146` | `105` | `48.346` | **54.006 / 54.006** (`100.00%`) | ✅ |
| **WA-3.0** (`vendor/wa-3.0/test/`) | **265 / 265** | `2.246` / `2.246` | `1.966` / `2.722` | `281` | `58.108` | **65.323 / 65.323** (`100.00%`) | ✅ |
| **Consolidado W3C WAST** | **486 / 486** | `4.625` / `4.625` | `4.867` / `5.857` | `491` | `122.759` | **138.599 / 138.599** (`100.00%`) | ✅ |

### 3.2 Conformidade Interna Multi-Backend (`01_compliance_all.py`)

| Suíte | Arquivos | `in` | `vm+vmr` | `llvm` | `wat/was 1.0` | `wat/was 2.0` | `wat/was 3.0` | Sub-Checks Verdes | Regressões |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **CA — Canon** | **396 / 396** | `395✅` `1🟦` | `395✅` `1🟦` | `396✅` | `384✅` `12🟦` | `384✅` `12🟦` | `384✅` `12🟦` | **3.960 / 3.960** (`100.00%`, `75🟦`) | `0` |
| **NR — Numerical Recipes** | **205 / 205** | `205✅` | `205✅` | `205✅` | `205✅` | `205✅` | `205✅` | **2.050 / 2.050** (`100.00%`) | `0` |
| **SA — Scientific Algorithms** | **1.741 / 1.741** | `1.741✅` | `1.741✅` | `1.741✅` | `1.741✅` | `1.741✅` | `1.741✅` | **17.410 / 17.410** (`100.00%`) | `0` |
| **Total Consolidado (`ALL`)** | **2.342 / 2.342** | **2.342** | **2.342** | **2.342** | **2.342** | **2.342** | **2.342** | **23.420 / 23.420** (`100.00%`) | **`0`** |

### 3.3 Paridade com Executores & Validadores Externos (`02_compliance_wasmer.py`)

| Suíte | Arquivos | WASI Puros `✅` | Internos (`Was1Vm`/`Was2Vm`/`Was3Vm`) | Externos (`wasmer` + `node`) | Validadores (`WABT 1.0/2.0` + `wasm-tools 3.0`) | Status |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **CA — Canon** | **396 / 396** | **347 / 347** | `384✅` `12🟦` | `335✅` `61🟦` (`49 HOST_ABI` + `12 TGT`) | `384✅` `12🟦` | ✅ (`100.00%`, `0 ❌`) |
| **NR — Numerical Recipes** | **205 / 205** | **205 / 205** | `205✅` | `205✅` | `205✅` | ✅ (`100.00%`, `0 ❌`) |
| **SA — Scientific Algorithms** | **1.741 / 1.741** | **1.741 / 1.741** | `1.741✅` | `1.741✅` | `1.741✅` | ✅ (`100.00%`, `0 ❌`) |

---

## 🛠️ 4. Como Validar a Versão 1.2.0

```powershell
# 1. Executar testes unitarios e de ABI do workspace Rust (fluxrt, fluxvm, fluxrt-abi-tests)
cargo test --manifest-path runtime\Cargo.toml

# 2. Recompilar runtime Rust, fixpoint do compilador e ferramentas em bin/
.\scripts\bootstrap.bat

# 3. Conferir identidades CLI --version e sonda poliglota nativa
foreach ($tool in 'fluxc','fluxvm','fluxbuilder','fluxfmt','fluxlinter','fluxlsp','fluxwas','fluxwast') {
    & ".\bin\$tool.exe" --version
}
.\bin\fluxbuilder.exe --polyglot-probe

# 4. Rodar auditorias completas de conformidade e paridade bilingue
python examples/00_compliance_wast.py --jobs 6
python examples/01_compliance_all.py --ca --jobs 6
python examples/02_compliance_wasmer.py --ca --jobs 6
python scripts/docs/check_i18n_parity.py
```

---

## 📋 5. Próximos Passos (`Marco 5 — v1.3.0`)

A base Rust Stage-0 consolidada na versão `1.2.0` habilita o próximo ciclo (**v1.3.0**):
- Introdução no compilador de `--freestanding` (`SEM016`), `--lib`, `--emit-obj`, `export "<abi>"` sem envelope `%flux.result` e builtins `i128` (`__divti3..__udivmodti4`).
- Portagem completa dos **627 símbolos ABI** do runtime e do motor `fluxvm` v2 para `.fdsl`/`.flux` puro em `runtime_flux/`, arquivando o runtime Rust em `Deprecated/runtime_rust/` após certificação de fixpoint em `x86_64`, `aarch64` e `riscv64`.

---

*TheFlux Core Engineering Team — Dezembro de 2026.*
