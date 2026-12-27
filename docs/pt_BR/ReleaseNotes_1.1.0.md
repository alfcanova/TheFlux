# TheFlux v1.1.0 Notas de Lançamento (Release Notes)

> **Data de Lançamento**: Dezembro de 2026  
> **Versão**: `1.1.0` — *WebAssembly 1.0 / 2.0 / 3.0 Unificados (100% W3C), Continuação de Linha, Indentação de 3 Espaços, Playground WASI e Certificação Integral*  
> **Status**: Estável / 100% Auto-Hospedado  
> **Licença**: GNU General Public License v3.0 (GPL-3.0)  
> **Suíte Oficial W3C (`.wast`)**: **`486 / 486` arquivos (`138.599 / 138.599` diretivas W3C = 100,00%)** em `WA-1.0`, `WA-2.0` e `WA-3.0`  
> **Conformidade Interna Multi-Suite (`01_compliance_all.py`)**: **`2.325 / 2.325` programas (`100,00%`)** — CA `379/379` (`100%`), NR `205/205` (`100%`), SA `1.741/1.741` (`100%`)  
> **Validação Externa (`02_compliance_wasmer.py`)**: `WABT 1.0/2.0` & `wasm-tools 3.0` **`100%`** | `wasmer + node`: CA WASI Puro `338/338` (`100%`), NR `205/205` (`100%`), SA `1.741/1.741` (`100%`)

---

## 🌟 1. Resumo Executivo: Consolidação da Versão 1.1.0

A versão **1.1.0** consolida a evolução completa da infraestrutura WebAssembly multi-versão (**1.0, 2.0 e 3.0**), fecha **100% de conformidade** nas suítes canônicas e científicas (**2.325/2.325 programas**) e na suíte oficial do W3C (**486/486 arquivos `.wast`**, **138.599 diretivas**), além de padronizar a sintaxe de indentação (3 espaços), implementar continuação lógica de linha e integrar o playground `web_wasm` ao compilador auto-hospedado:

1. **Engines WebAssembly 1.0, 2.0 e 3.0 Unificadas (`was-1.0`, `was-2.0`, `was-3.0`)**:
   - Arquitetura modular completa em [`src/CompilerLib/backends/was/`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/was/) e [`src/CompilerLib/backends/wat/`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/wat/) com AST, codecs WAT/binário, validadores, VMs internas, lowering e runtime para **WA-1.0**, **WA-2.0** (SIMD128, bulk memory, reference types) e **WA-3.0** (Memory64, WasmGC com `struct.new` / `Was3GcHeap`, Tail Calls `return_call`, Exception Handling `try_table`).
   - Criação das ferramentas CLI dedicadas [`bin/fluxwas.exe`](file:///D:/Projetos/TheFlux/bin/fluxwas.exe) ([`src/tools/fluxwas/`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/)) e [`bin/fluxwast.exe`](file:///D:/Projetos/TheFlux/bin/fluxwast.exe) ([`src/tools/fluxwast/`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/)).
   - Arquivamento dos exemplos e intrinsics legados obsoletos em `Deprecated/`.

2. **Certificação 100% na Suíte Oficial W3C WebAssembly (`00_compliance_wast.py`)**:
   - Validação integral das especificações oficiais W3C em `vendor/wa-1.0/test/`, `vendor/wa-2.0/test/` e `vendor/wa-3.0/test/` via `fluxwast.exe`:
     - **WA-1.0**: `73/73` arquivos (**`19.270 / 19.270`** diretivas) — **100,00%**
     - **WA-2.0**: `148/148` arquivos (**`54.006 / 54.006`** diretivas) — **100,00%**
     - **WA-3.0**: `265/265` arquivos (**`65.323 / 65.323`** diretivas) — **100,00%**
   - Ajuste do teto de memória por subprocesso em [`examples/00_compliance_wast.py`](file:///D:/Projetos/TheFlux/examples/00_compliance_wast.py) para `4096 MB` (`4.0 GiB`), garantindo execução estável dos testes intensivos de `memory64` (`memory_copy64`, `memory_fill64`, `memory_grow64`).

3. **Certificação 100% Multi-Suite e Cruzada Externa (`01_compliance_all.py` & `02_compliance_wasmer.py`)**:
   - **Todos os 2.325 programas** das suítes **CA (`379/379`)**, **NR (`205/205`)** e **SA (`1.741/1.741`)** — incluindo a resolução definitiva de [`ExampleOfFundamentosOrdenacaoBurst.flux`](file:///D:/Projetos/TheFlux/examples/ScientificAlgorithms/01_foundations/ExampleOfFundamentosOrdenacaoBurst.flux) — atingiram **100,00%** em todos os 10 sub-checks internos (`in`, `vm+vmr`, `llvm`, `wat/was 1.0`, `2.0`, `3.0`).
   - Validação cruzada em [`examples/02_compliance_wasmer.py`](file:///D:/Projetos/TheFlux/examples/02_compliance_wasmer.py) contra `wasmer`, `node`, `WABT 1.0/2.0` (`wat2wasm` + `wasm-validate`) e `wasm-tools 3.0`, com ressalva arquitetural explícita para os 41 módulos de host nativo (`HOST_ABI_UNSUPPORTED` / `"flux_host"."call"`, certificados via `01_compliance_all.py`).

4. **Indentação de 3 Espaços, Continuação de Linha e Playground `web_wasm`**:
   - Migração da indentação canônica para **3 espaços** no compilador, formatador (`fluxfmt`), linter (`fluxlinter`), LSP (`fluxlsp`) e em todas as suítes de exemplos.
   - Implementação completa de **continuação / quebra de linha lógica** em [`LexerCore.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/lexer/LexerCore.fdsl) e [`ParseExprs.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/parser/ParseExprs.fdsl) (preservando separadores `NEWLINE` de `struct` e `match` dentro de `(...)` e descartando `NEWLINE` antes de `)`/`]`), coberta pelos novos exemplos [`ExampleOfLineContinuationDelimiters.flux`](file:///D:/Projetos/TheFlux/examples/Canon/ExampleOfLineContinuationDelimiters.flux) e [`ExampleOfLineContinuationOperators.flux`](file:///D:/Projetos/TheFlux/examples/Canon/ExampleOfLineContinuationOperators.flux).
   - Integração do playground [`web_wasm/`](file:///D:/Projetos/TheFlux/web_wasm/index.html) ao compilador 100% auto-hospedado com sistema de arquivos WASI ([`wasi_runtime.js`](file:///D:/Projetos/TheFlux/web_wasm/wasi_runtime.js), [`wasi_worker.js`](file:///D:/Projetos/TheFlux/web_wasm/wasi_worker.js)) e suporte a `t_was` / seleção de pastas.

---

## 🚀 2. Detalhamento Técnico das Melhorias

### 2.1 Infraestrutura WebAssembly 1.0 / 2.0 / 3.0 e Ferramentas

- **Backends Modulares (`was-1.0`, `was-2.0`, `was-3.0`)**:
  - Separação limpa por especificação com ASTs, codecs WAT/binário, validadores estáticos e máquinas virtuais dedicadas (`Was1Vm`, `Was2Vm`, `Was3Vm`), além do bridge de host [`WasHostBridge.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/backends/was/WasHostBridge.fdsl) e helpers compartilhados (`WasSharedCompress`, `WasSharedDsl`, `WasSharedHelpers`, `WasSharedStdlib`).
  - Em `was-3.0`, suporte a **WasmGC** (`struct.new`, `Was3GcHeap.fdsl`), **Tail Calls** (`return_call`), **Exception Handling** (`try_table` + `throw 0` para `emit(fail, ...)`), **Memory64** e **Relaxed SIMD**.
- **Toolchain Wasm Dedicada**:
  - `bin/fluxwas.exe` unifica execução e conversão WAT/WASM para as 3 versões.
  - `bin/fluxwast.exe` executa scripts `.wast` oficiais W3C com modo `--machine` para auditoria automatizada.

### 2.2 Regras Léxicas e Sintáticas (Indentação e Continuação de Linha)

- **Indentação Canônica de 3 Espaços**: Padronização do rastreamento de indentação em [`src/CompilerLib/lexer/IndentTracker.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/lexer/IndentTracker.fdsl), [`fluxfmt.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxfmt/fluxfmt.flux), [`fluxlinter.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxlinter/fluxlinter.flux), [`fluxlsp.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxlsp/fluxlsp.flux) e suítes `Canon`, `NumericalRecipes` e `ScientificAlgorithms`.
- **Continuação de Linha em Operadores e Delimitadores**:
  - [`LexerCore.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/lexer/LexerCore.fdsl): `lexerIsLineContinuationOp` passa a incluir `(`, `[` e `,` ao lado dos operadores infixos, de atribuição composta, dataflow (`-->`, `==>`) e acesso (`.`, `::`, `..`, `in`), removendo a supressão cega por `pb_depth > 0` para manter `NEWLINE` entre campos de construtores `struct` e padrões `match` sem vírgula.
  - [`ParseExprs.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/parser/ParseExprs.fdsl): adição de `parseExprSkipNewlines` antes do fechamento `)` em agrupamentos/casts e antes de `]` / `,` / `..` em indexações e fatiamentos.

### 2.3 Runtime C, Playground `web_wasm` e Versão `1.1.0`

- **Runtime Modular C**: Refinamentos em [`runtime/src/collections/list.c`](file:///D:/Projetos/TheFlux/runtime/src/collections/list.c), [`map.c`](file:///D:/Projetos/TheFlux/runtime/src/collections/map.c), [`set.c`](file:///D:/Projetos/TheFlux/runtime/src/collections/set.c), [`core/value.c`](file:///D:/Projetos/TheFlux/runtime/src/core/value.c), [`io/file.c`](file:///D:/Projetos/TheFlux/runtime/src/io/file.c), [`memory/arena.c`](file:///D:/Projetos/TheFlux/runtime/src/memory/arena.c) e [`strings/string.c`](file:///D:/Projetos/TheFlux/runtime/src/strings/string.c).
- **Playground `web_wasm`**: Atualização de [`web_wasm/server.py`](file:///D:/Projetos/TheFlux/web_wasm/server.py), [`web_wasm/index.html`](file:///D:/Projetos/TheFlux/web_wasm/index.html), [`web_wasm/wasi_worker.js`](file:///D:/Projetos/TheFlux/web_wasm/wasi_worker.js) e adição de [`web_wasm/wasi_runtime.js`](file:///D:/Projetos/TheFlux/web_wasm/wasi_runtime.js) com filesystem WASI virtual e suporte a seleção de pastas/arquivos.
- **Sincronização de Versão (`1.1.0`)**: Atualização uniforme em [`src/version.md`](file:///D:/Projetos/TheFlux/src/version.md), [`src/main.flux`](file:///D:/Projetos/TheFlux/src/main.flux), backends (`InterpBackend`, `StdLibBridge`, `WasSharedStdlib`), ferramentas CLI (`fluxbuilder`, `fluxfmt`, `fluxlinter`, `fluxlsp`, `fluxvm`, `fluxwas`) e runtime C (`flux_input.c`, `fvm_main.c`, `std_runtime.c`).

---

## 📊 3. Matriz Consolidada de Conformidade (v1.1.0)

### 3.1 Suíte Interna Completa (`01_compliance_all.py`)

| Suíte | Baseline Oficial | `in` | `vm+vmr` | `llvm` | `wat/was 1.0` | `wat/was 2.0` | `wat/was 3.0` | `result` |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **CA — Canon** | [`compliance_ALL_CA00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_ALL_CA00.md) | 379/379 | 379/379 | 379/379 | 379/379 | 379/379 | 379/379 | **100,00%** ✅ |
| **NR — Numerical Recipes** | [`compliance_ALL_NR00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_ALL_NR00.md) | 205/205 | 205/205 | 205/205 | 205/205 | 205/205 | 205/205 | **100,00%** ✅ |
| **SA — Scientific Algorithms** | [`compliance_ALL_SA00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_ALL_SA00.md) | 1741/1741 | 1741/1741 | 1741/1741 | 1741/1741 | 1741/1741 | 1741/1741 | **100,00%** ✅ |
| **Consolidado** | **CA + NR + SA** | **2325/2325** | **2325/2325** | **2325/2325** | **2325/2325** | **2325/2325** | **2325/2325** | **100,00%** ✅ |

### 3.2 Suíte Oficial W3C WebAssembly (`00_compliance_wast.py` — [`compliance_WAST_ALL00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_WAST_ALL00.md))

| Especificação W3C | Arquivos `.wast` | `mod+rt` | `mal` | `inv` | `lnk` | `exec` | Diretivas W3C (`asserts`) | Status |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **WA-1.0** | 73/73 | 100% | 100% | 100% | 100% | 100% | **19.270 / 19.270** | **100,00%** ✅ |
| **WA-2.0** | 148/148 | 100% | 100% | 100% | 100% | 100% | **54.006 / 54.006** | **100,00%** ✅ |
| **WA-3.0** | 265/265 | 100% | 100% | 100% | 100% | 100% | **65.323 / 65.323** | **100,00%** ✅ |
| **Consolidado W3C** | **486/486** | **100%** | **100%** | **100%** | **100%** | **100%** | **138.599 / 138.599** | **100,00%** ✅ |

### 3.3 Validação Externa (`02_compliance_wasmer.py`)

| Suíte | Baseline Oficial | `IN` | `VM Interna (1/2/3)` | `WABT 1.0/2.0` | `wasm-tools 3.0` | `wasmer + node` (WASI Puro) |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: |
| **CA — Canon** | [`compliance_WASMER_CA00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_WASMER_CA00.md) | 379/379 ✅ | 379/379 ✅ | 379/379 ✅ | 379/379 ✅ | **338/338** ✅ *(41 `HOST_ABI_UNSUPPORTED` via `fluxwas`)* |
| **NR — Numerical Recipes** | [`compliance_WASMER_NR00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_WASMER_NR00.md) | 205/205 ✅ | 205/205 ✅ | 205/205 ✅ | 205/205 ✅ | **205/205** ✅ |
| **SA — Scientific Algorithms** | [`compliance_WASMER_SA00.md`](file:///D:/Projetos/TheFlux/examples/00_Standarts/compliance_WASMER_SA00.md) | 1741/1741 ✅ | 1741/1741 ✅ | 1741/1741 ✅ | 1741/1741 ✅ | **1741/1741** ✅ |

---

## 📋 4. Próximos Passos / Roadmap Futuro ([`docs/TODO.md`](file:///D:/Projetos/TheFlux/docs/TODO.md))

- **Detecção de Processador e Extensões ISA**: Detecção automática de arquitetura e capacidades da CPU em tempo de compilação e execução (CPUID / *runtime dispatch* para extensões como SSE4.2, AVX2, AVX-512, FMA em x86-64 e NEON/SVE em ARM64), visando acelerar operações numéricas, vetoriais, matriciais e do runtime C.
- **Implementação de Flags de Otimização**: Suporte a flags explícitas de nível de otimização e alvo na CLI (`-O0`, `-O1`, `-O2`, `-O3`, `--march`, `--mtune`, entre outras) integradas ao backend LLVM, passes de IR e invocação do `clang` (atualmente fixa em `-O2`).
- **Otimização das Ferramentas do Compilador**: Recompilação e otimização de toda a suíte de ferramentas nativas (`fluxc`, `fluxvm`, `fluxwas`, `fluxwast`, `fluxbuilder`, `fluxfmt`, `fluxlinter`, `fluxlsp`) tirando proveito das novas flags de otimização e detecção de ISA.
- **WebAssembly 3.0 Avançado**: Emissão nativa **Multi-Value** (retornos múltiplos sem empacotamento em struct), suporte a `return_call_indirect` e eventual adoção de **WASI 0.2 / Component Model**.
- **Otimizações P0/Fase 2**: Tabela de classificação ASCII no lexer, junção/streaming linear de IR no backend LLVM, formato binário compacto `.fbc` para `fluxvm` e gerenciamento de memória com Arena por unidade de tradução / SSO + contagem de referências no runtime C.

---

*TheFlux Core Engineering Team — Dezembro de 2026.*
