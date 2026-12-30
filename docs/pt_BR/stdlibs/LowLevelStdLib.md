# 📚 `LowLevelStdLib` — Memória Real em RAM, Ponteiros Brutos (`rawptr`), Atômicos, CPU e FFI Poliglota

> **Pilar Arquitetural**: Pilar 4 (Sistema, I/O & Rede)  
> **Status**: ✅ Homologado na v1.2.0 (`in`, FVM v2 `vm`/`vmr`, `llvm`, `wat`/`was` 1.0/2.0/3.0)  
> **Arquivo Mestre**: `stdlib/LowLevelStdLib/LowLevelStdLib.fdsl`  
> **Modo de Importação**: `use LowLevelStdLib` ou `use LowLevelStdLib::<Modulo>::<operacao>`

---

## 1. Visão Geral e Funcionalidades

A biblioteca padrão **`LowLevelStdLib`** integra o ecossistema oficial da linguagem TheFlux, fornecendo suporte de nível de sistema e algoritmos nativos certificados.

Camada de sistemas 100% real (zero simulação): alocação e acesso não-gerenciado em RAM (`LowLevelRawMem`, `LowLevelMemoryAccess`, `LowLevelBlockMemory`, `LowLevelBuffer` com `rawptr`), atômicos de hardware (`LowLevelAtomics`), armazenamento por thread (`LowLevelTls`), intrínsecos de CPU (`CPUID`/`XGETBV`/`RDTSC`), carga dinâmica e utilitários poliglotas (`LowLevelPolyglot`), alinhamento/endianness/bits e bindings diretos do sistema operacional (`LowLevelSysLibc`, `LowLevelSysPosix`, `LowLevelSysWin32`). Operações brutas exigem bloco explícito `unsafe { ... }` (`SEM017`); intrínsecos físicos de CPU e FFI do host são bloqueados em WebAssembly (`SEM018`/`SEM019`).

### 1.1 Características e Princípios de Design
- **Compilação e Fusão Estática**: Todos os módulos de domínio são fundidos no agente unificado `LowLevelStdLib` em tempo de compilação, sem sobrecarga (*overhead*) de despacho indireto.
- **Isolamento e Segurança**: As operações verificam limites operacionais e utilizam despacho por contratos formais rigorosos.
- **Compatibilidade Multi-Alvo**: Integração nativa no interpretador (`in`), FVM v2 (`vm`, `vmr` binário `FLXB`), nativo AOT (`llvm` sobre `libfluxrt` Rust) e alvos WebAssembly (`wat`/`was` 1.0, 2.0 e 3.0, exceto APIs de host ou hardware bloqueadas por `SEM018`/`SEM019`).

---

## 2. Estrutura Modular e Contratos

A biblioteca é composta por **17 módulos de domínio** e declara **269 operações públicas**:

| Arquivo de Domínio | Contrato Formal | Responsabilidade Principal | Qtd. Ops |
|---|---|---|:---:|
| `LowLevelAlignment.fdsl` | `LowLevelAlignmentContract` | Domínio especializado de `LowLevelAlignment` | 9 |
| `LowLevelAtomics.fdsl` | `LowLevelAtomicsContract` | Domínio especializado de `LowLevelAtomics` | 14 |
| `LowLevelBitInspection.fdsl` | `LowLevelBitInspectionContract` | Domínio especializado de `LowLevelBitInspection` | 12 |
| `LowLevelBitwise.fdsl` | `LowLevelBitwiseContract` | Domínio especializado de `LowLevelBitwise` | 7 |
| `LowLevelBlockMemory.fdsl` | `LowLevelBlockMemoryContract` | Domínio especializado de `LowLevelBlockMemory` | 5 |
| `LowLevelBuffer.fdsl` | `LowLevelBufferContract` | Domínio especializado de `LowLevelBuffer` | 14 |
| `LowLevelConstants.fdsl` | `LowLevelConstantsContract` | Domínio especializado de `LowLevelConstants` | 28 |
| `LowLevelCpuIntrinsic.fdsl` | `LowLevelCpuIntrinsicContract` | Domínio especializado de `LowLevelCpuIntrinsic` | 13 |
| `LowLevelEndianness.fdsl` | `LowLevelEndiannessContract` | Domínio especializado de `LowLevelEndianness` | 10 |
| `LowLevelMemoryAccess.fdsl` | `LowLevelMemoryAccessContract` | Domínio especializado de `LowLevelMemoryAccess` | 18 |
| `LowLevelPolyglot.fdsl` | `LowLevelPolyglotContract` | Domínio especializado de `LowLevelPolyglot` | 6 |
| `LowLevelRawMem.fdsl` | `LowLevelRawMemContract` | Domínio especializado de `LowLevelRawMem` | 47 |
| `LowLevelShiftRotate.fdsl` | `LowLevelShiftRotateContract` | Domínio especializado de `LowLevelShiftRotate` | 9 |
| `LowLevelSysLibc.fdsl` | `LowLevelSysLibcContract` | Domínio especializado de `LowLevelSysLibc` | 17 |
| `LowLevelSysPosix.fdsl` | `LowLevelSysPosixContract` | Domínio especializado de `LowLevelSysPosix` | 25 |
| `LowLevelSysWin32.fdsl` | `LowLevelSysWin32Contract` | Domínio especializado de `LowLevelSysWin32` | 16 |
| `LowLevelSysWin32.fdsl` | `LowLevelSysWinSockContract` | Domínio especializado de `LowLevelSysWin32` | 16 |
| `LowLevelTls.fdsl` | `LowLevelTlsContract` | Domínio especializado de `LowLevelTls` | 3 |

---

## 3. Tipos, Estruturas e Enumerações Públicas

A biblioteca `LowLevelStdLib` opera diretamente com os tipos nativos e primitivos da linguagem TheFlux (`string`, `int64`, `float64`, `bool`, `list of data`, etc.), sem exigir tipos compostos adicionais.

---

## 4. Catálogo Detalhado de Operações por Domínio

### 4.1 Contrato `LowLevelAlignmentContract` (`LowLevelAlignment.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowIsAligned` | `op lowIsAligned (as int64: address, as int64: alignment) as bool` | `bool` |
| `lowAlignForward` | `op lowAlignForward (as int64: address, as int64: alignment) as int64` | `int64` |
| `lowAlignBackward` | `op lowAlignBackward (as int64: address, as int64: alignment) as int64` | `int64` |
| `lowAlignmentPadding` | `op lowAlignmentPadding (as int64: address, as int64: alignment) as int64` | `int64` |
| `lowAddressOffset` | `op lowAddressOffset (as int64: base_address, as int64: offset_bytes) as int64` | `int64` |
| `lowAddressDifference` | `op lowAddressDifference (as int64: addr1, as int64: addr2) as int64` | `int64` |
| `lowSizeOfStruct` | `op lowSizeOfStruct (as string: struct_name) as int64` | `int64` |
| `lowAlignOfStruct` | `op lowAlignOfStruct (as string: struct_name) as int64` | `int64` |
| `lowOffsetOf` | `op lowOffsetOf (as string: struct_name, as string: field_name) as int64` | `int64` |

#### Ficha Técnica das Operações:

##### `op lowIsAligned`
```flux
op lowIsAligned (as int64: address, as int64: alignment) as bool
```
- **Parâmetros**:
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
  - `alignment` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowIsAligned` no domínio `LowLevelAlignmentContract`.

##### `op lowAlignForward`
```flux
op lowAlignForward (as int64: address, as int64: alignment) as int64
```
- **Parâmetros**:
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
  - `alignment` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAlignForward` no domínio `LowLevelAlignmentContract`.

##### `op lowAlignBackward`
```flux
op lowAlignBackward (as int64: address, as int64: alignment) as int64
```
- **Parâmetros**:
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
  - `alignment` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAlignBackward` no domínio `LowLevelAlignmentContract`.

##### `op lowAlignmentPadding`
```flux
op lowAlignmentPadding (as int64: address, as int64: alignment) as int64
```
- **Parâmetros**:
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
  - `alignment` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAlignmentPadding` no domínio `LowLevelAlignmentContract`.

##### `op lowAddressOffset`
```flux
op lowAddressOffset (as int64: base_address, as int64: offset_bytes) as int64
```
- **Parâmetros**:
  - `base_address` (`int64`): Parâmetro de entrada para processamento da operação.
  - `offset_bytes` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAddressOffset` no domínio `LowLevelAlignmentContract`.

##### `op lowAddressDifference`
```flux
op lowAddressDifference (as int64: addr1, as int64: addr2) as int64
```
- **Parâmetros**:
  - `addr1` (`int64`): Parâmetro de entrada para processamento da operação.
  - `addr2` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAddressDifference` no domínio `LowLevelAlignmentContract`.

##### `op lowSizeOfStruct`
```flux
op lowSizeOfStruct (as string: struct_name) as int64
```
- **Parâmetros**:
  - `struct_name` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowSizeOfStruct` no domínio `LowLevelAlignmentContract`.

##### `op lowAlignOfStruct`
```flux
op lowAlignOfStruct (as string: struct_name) as int64
```
- **Parâmetros**:
  - `struct_name` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAlignOfStruct` no domínio `LowLevelAlignmentContract`.

##### `op lowOffsetOf`
```flux
op lowOffsetOf (as string: struct_name, as string: field_name) as int64
```
- **Parâmetros**:
  - `struct_name` (`string`): Parâmetro de entrada para processamento da operação.
  - `field_name` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowOffsetOf` no domínio `LowLevelAlignmentContract`.

### 4.2 Contrato `LowLevelAtomicsContract` (`LowLevelAtomics.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowAtomicLoadI32` | `op lowAtomicLoadI32 (as rawptr: p) as int64` | `int64` |
| `lowAtomicLoadI64` | `op lowAtomicLoadI64 (as rawptr: p) as int64` | `int64` |
| `lowAtomicStoreI32` | `op lowAtomicStoreI32 (as rawptr: p, as int64: val) as bool` | `bool` |
| `lowAtomicStoreI64` | `op lowAtomicStoreI64 (as rawptr: p, as int64: val) as bool` | `bool` |
| `lowAtomicFetchAddI32` | `op lowAtomicFetchAddI32 (as rawptr: p, as int64: delta) as int64` | `int64` |
| `lowAtomicFetchAddI64` | `op lowAtomicFetchAddI64 (as rawptr: p, as int64: delta) as int64` | `int64` |
| `lowAtomicFetchSubI32` | `op lowAtomicFetchSubI32 (as rawptr: p, as int64: delta) as int64` | `int64` |
| `lowAtomicFetchSubI64` | `op lowAtomicFetchSubI64 (as rawptr: p, as int64: delta) as int64` | `int64` |
| `lowAtomicCasI32` | `op lowAtomicCasI32 (as rawptr: p, as int64: expected, as int64: desired) as bool` | `bool` |
| `lowAtomicCasI64` | `op lowAtomicCasI64 (as rawptr: p, as int64: expected, as int64: desired) as bool` | `bool` |
| `lowAtomicXchgI32` | `op lowAtomicXchgI32 (as rawptr: p, as int64: desired) as int64` | `int64` |
| `lowAtomicXchgI64` | `op lowAtomicXchgI64 (as rawptr: p, as int64: desired) as int64` | `int64` |
| `lowAtomicFenceSeqCst` | `op lowAtomicFenceSeqCst () as bool` | `bool` |
| `lowAtomicFenceAcqRel` | `op lowAtomicFenceAcqRel () as bool` | `bool` |

#### Ficha Técnica das Operações:

##### `op lowAtomicLoadI32`
```flux
op lowAtomicLoadI32 (as rawptr: p) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicLoadI32` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicLoadI64`
```flux
op lowAtomicLoadI64 (as rawptr: p) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicLoadI64` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicStoreI32`
```flux
op lowAtomicStoreI32 (as rawptr: p, as int64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicStoreI32` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicStoreI64`
```flux
op lowAtomicStoreI64 (as rawptr: p, as int64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicStoreI64` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicFetchAddI32`
```flux
op lowAtomicFetchAddI32 (as rawptr: p, as int64: delta) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `delta` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicFetchAddI32` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicFetchAddI64`
```flux
op lowAtomicFetchAddI64 (as rawptr: p, as int64: delta) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `delta` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicFetchAddI64` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicFetchSubI32`
```flux
op lowAtomicFetchSubI32 (as rawptr: p, as int64: delta) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `delta` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicFetchSubI32` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicFetchSubI64`
```flux
op lowAtomicFetchSubI64 (as rawptr: p, as int64: delta) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `delta` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicFetchSubI64` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicCasI32`
```flux
op lowAtomicCasI32 (as rawptr: p, as int64: expected, as int64: desired) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `expected` (`int64`): Parâmetro de entrada para processamento da operação.
  - `desired` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicCasI32` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicCasI64`
```flux
op lowAtomicCasI64 (as rawptr: p, as int64: expected, as int64: desired) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `expected` (`int64`): Parâmetro de entrada para processamento da operação.
  - `desired` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicCasI64` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicXchgI32`
```flux
op lowAtomicXchgI32 (as rawptr: p, as int64: desired) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `desired` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicXchgI32` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicXchgI64`
```flux
op lowAtomicXchgI64 (as rawptr: p, as int64: desired) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `desired` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicXchgI64` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicFenceSeqCst`
```flux
op lowAtomicFenceSeqCst () as bool
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicFenceSeqCst` no domínio `LowLevelAtomicsContract`.

##### `op lowAtomicFenceAcqRel`
```flux
op lowAtomicFenceAcqRel () as bool
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowAtomicFenceAcqRel` no domínio `LowLevelAtomicsContract`.

### 4.3 Contrato `LowLevelBitInspectionContract` (`LowLevelBitInspection.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowBitCheck` | `op lowBitCheck (as int64: value, as int64: bit_index) as bool` | `bool` |
| `lowBitSet` | `op lowBitSet (as int64: value, as int64: bit_index) as int64` | `int64` |
| `lowBitClear` | `op lowBitClear (as int64: value, as int64: bit_index) as int64` | `int64` |
| `lowBitToggle` | `op lowBitToggle (as int64: value, as int64: bit_index) as int64` | `int64` |
| `lowBitWrite` | `op lowBitWrite (as int64: value, as int64: bit_index, as bool: state) as int64` | `int64` |
| `lowPopCount` | `op lowPopCount (as int64: value) as int64` | `int64` |
| `lowCountLeadingZeros` | `op lowCountLeadingZeros (as int64: value, as int64: width) as int64` | `int64` |
| `lowCountTrailingZeros` | `op lowCountTrailingZeros (as int64: value) as int64` | `int64` |
| `lowParity` | `op lowParity (as int64: value) as int64` | `int64` |
| `lowReverseBits` | `op lowReverseBits (as int64: value, as int64: width) as int64` | `int64` |
| `lowBitExtract` | `op lowBitExtract (as int64: value, as int64: start_bit, as int64: num_bits) as int64` | `int64` |
| `lowBitInsert` | `op lowBitInsert (as int64: target, as int64: source, as int64: start_bit, as int64: num_bits) as int64` | `int64` |

#### Ficha Técnica das Operações:

##### `op lowBitCheck`
```flux
op lowBitCheck (as int64: value, as int64: bit_index) as bool
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bit_index` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitCheck` no domínio `LowLevelBitInspectionContract`.

##### `op lowBitSet`
```flux
op lowBitSet (as int64: value, as int64: bit_index) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bit_index` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitSet` no domínio `LowLevelBitInspectionContract`.

##### `op lowBitClear`
```flux
op lowBitClear (as int64: value, as int64: bit_index) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bit_index` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitClear` no domínio `LowLevelBitInspectionContract`.

##### `op lowBitToggle`
```flux
op lowBitToggle (as int64: value, as int64: bit_index) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bit_index` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitToggle` no domínio `LowLevelBitInspectionContract`.

##### `op lowBitWrite`
```flux
op lowBitWrite (as int64: value, as int64: bit_index, as bool: state) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bit_index` (`int64`): Parâmetro de entrada para processamento da operação.
  - `state` (`bool`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitWrite` no domínio `LowLevelBitInspectionContract`.

##### `op lowPopCount`
```flux
op lowPopCount (as int64: value) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowPopCount` no domínio `LowLevelBitInspectionContract`.

##### `op lowCountLeadingZeros`
```flux
op lowCountLeadingZeros (as int64: value, as int64: width) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `width` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCountLeadingZeros` no domínio `LowLevelBitInspectionContract`.

##### `op lowCountTrailingZeros`
```flux
op lowCountTrailingZeros (as int64: value) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCountTrailingZeros` no domínio `LowLevelBitInspectionContract`.

##### `op lowParity`
```flux
op lowParity (as int64: value) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowParity` no domínio `LowLevelBitInspectionContract`.

##### `op lowReverseBits`
```flux
op lowReverseBits (as int64: value, as int64: width) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `width` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowReverseBits` no domínio `LowLevelBitInspectionContract`.

##### `op lowBitExtract`
```flux
op lowBitExtract (as int64: value, as int64: start_bit, as int64: num_bits) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `start_bit` (`int64`): Parâmetro de entrada para processamento da operação.
  - `num_bits` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitExtract` no domínio `LowLevelBitInspectionContract`.

##### `op lowBitInsert`
```flux
op lowBitInsert (as int64: target, as int64: source, as int64: start_bit, as int64: num_bits) as int64
```
- **Parâmetros**:
  - `target` (`int64`): Parâmetro de entrada para processamento da operação.
  - `source` (`int64`): Parâmetro de entrada para processamento da operação.
  - `start_bit` (`int64`): Parâmetro de entrada para processamento da operação.
  - `num_bits` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitInsert` no domínio `LowLevelBitInspectionContract`.

### 4.4 Contrato `LowLevelBitwiseContract` (`LowLevelBitwise.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowBitAnd` | `op lowBitAnd (as int64: a, as int64: b) as int64` | `int64` |
| `lowBitOr` | `op lowBitOr (as int64: a, as int64: b) as int64` | `int64` |
| `lowBitXor` | `op lowBitXor (as int64: a, as int64: b) as int64` | `int64` |
| `lowBitNot` | `op lowBitNot (as int64: a) as int64` | `int64` |
| `lowBitNand` | `op lowBitNand (as int64: a, as int64: b) as int64` | `int64` |
| `lowBitNor` | `op lowBitNor (as int64: a, as int64: b) as int64` | `int64` |
| `lowBitXnor` | `op lowBitXnor (as int64: a, as int64: b) as int64` | `int64` |

#### Ficha Técnica das Operações:

##### `op lowBitAnd`
```flux
op lowBitAnd (as int64: a, as int64: b) as int64
```
- **Parâmetros**:
  - `a` (`int64`): Parâmetro de entrada para processamento da operação.
  - `b` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitAnd` no domínio `LowLevelBitwiseContract`.

##### `op lowBitOr`
```flux
op lowBitOr (as int64: a, as int64: b) as int64
```
- **Parâmetros**:
  - `a` (`int64`): Parâmetro de entrada para processamento da operação.
  - `b` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitOr` no domínio `LowLevelBitwiseContract`.

##### `op lowBitXor`
```flux
op lowBitXor (as int64: a, as int64: b) as int64
```
- **Parâmetros**:
  - `a` (`int64`): Parâmetro de entrada para processamento da operação.
  - `b` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitXor` no domínio `LowLevelBitwiseContract`.

##### `op lowBitNot`
```flux
op lowBitNot (as int64: a) as int64
```
- **Parâmetros**:
  - `a` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitNot` no domínio `LowLevelBitwiseContract`.

##### `op lowBitNand`
```flux
op lowBitNand (as int64: a, as int64: b) as int64
```
- **Parâmetros**:
  - `a` (`int64`): Parâmetro de entrada para processamento da operação.
  - `b` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitNand` no domínio `LowLevelBitwiseContract`.

##### `op lowBitNor`
```flux
op lowBitNor (as int64: a, as int64: b) as int64
```
- **Parâmetros**:
  - `a` (`int64`): Parâmetro de entrada para processamento da operação.
  - `b` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitNor` no domínio `LowLevelBitwiseContract`.

##### `op lowBitXnor`
```flux
op lowBitXnor (as int64: a, as int64: b) as int64
```
- **Parâmetros**:
  - `a` (`int64`): Parâmetro de entrada para processamento da operação.
  - `b` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBitXnor` no domínio `LowLevelBitwiseContract`.

### 4.5 Contrato `LowLevelBlockMemoryContract` (`LowLevelBlockMemory.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowMemoryCopy` | `op lowMemoryCopy (as int64: mem, as int64: src_addr, as int64: dst_addr, as int64: count) as int64` | `int64` |
| `lowMemorySet` | `op lowMemorySet (as int64: mem, as int64: dst_addr, as int64: byte_val, as int64: count) as int64` | `int64` |
| `lowMemoryCompare` | `op lowMemoryCompare (as int64: mem, as int64: addr1, as int64: addr2, as int64: count) as int64` | `int64` |
| `lowMemoryClear` | `op lowMemoryClear (as int64: mem, as int64: address, as int64: count) as int64` | `int64` |
| `lowMemoryDump` | `op lowMemoryDump (as int64: mem, as int64: address, as int64: count) as string` | `string` |

#### Ficha Técnica das Operações:

##### `op lowMemoryCopy`
```flux
op lowMemoryCopy (as int64: mem, as int64: src_addr, as int64: dst_addr, as int64: count) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `src_addr` (`int64`): Parâmetro de entrada para processamento da operação.
  - `dst_addr` (`int64`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryCopy` no domínio `LowLevelBlockMemoryContract`.

##### `op lowMemorySet`
```flux
op lowMemorySet (as int64: mem, as int64: dst_addr, as int64: byte_val, as int64: count) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `dst_addr` (`int64`): Parâmetro de entrada para processamento da operação.
  - `byte_val` (`int64`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemorySet` no domínio `LowLevelBlockMemoryContract`.

##### `op lowMemoryCompare`
```flux
op lowMemoryCompare (as int64: mem, as int64: addr1, as int64: addr2, as int64: count) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `addr1` (`int64`): Parâmetro de entrada para processamento da operação.
  - `addr2` (`int64`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryCompare` no domínio `LowLevelBlockMemoryContract`.

##### `op lowMemoryClear`
```flux
op lowMemoryClear (as int64: mem, as int64: address, as int64: count) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryClear` no domínio `LowLevelBlockMemoryContract`.

##### `op lowMemoryDump`
```flux
op lowMemoryDump (as int64: mem, as int64: address, as int64: count) as string
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `string`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryDump` no domínio `LowLevelBlockMemoryContract`.

### 4.6 Contrato `LowLevelBufferContract` (`LowLevelBuffer.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowBufferNew` | `op lowBufferNew (as int64: capacity) as int64` | `int64` |
| `lowBufferFree` | `op lowBufferFree (as int64: buf) as bool` | `bool` |
| `lowBufferLength` | `op lowBufferLength (as int64: buf) as int64` | `int64` |
| `lowBufferCapacity` | `op lowBufferCapacity (as int64: buf) as int64` | `int64` |
| `lowBufferWriteByte` | `op lowBufferWriteByte (as int64: buf, as int64: val) as int64` | `int64` |
| `lowBufferWriteHWord` | `op lowBufferWriteHWord (as int64: buf, as int64: val) as int64` | `int64` |
| `lowBufferWriteWord` | `op lowBufferWriteWord (as int64: buf, as int64: val) as int64` | `int64` |
| `lowBufferWriteDWord` | `op lowBufferWriteDWord (as int64: buf, as int64: val) as int64` | `int64` |
| `lowBufferReadByte` | `op lowBufferReadByte (as int64: buf, as int64: offset) as int64` | `int64` |
| `lowBufferReadHWord` | `op lowBufferReadHWord (as int64: buf, as int64: offset) as int64` | `int64` |
| `lowBufferReadWord` | `op lowBufferReadWord (as int64: buf, as int64: offset) as int64` | `int64` |
| `lowBufferReadDWord` | `op lowBufferReadDWord (as int64: buf, as int64: offset) as int64` | `int64` |
| `lowBufferToHex` | `op lowBufferToHex (as int64: buf) as string` | `string` |
| `lowBufferFromHex` | `op lowBufferFromHex (as string: hex_str) as int64` | `int64` |

#### Ficha Técnica das Operações:

##### `op lowBufferNew`
```flux
op lowBufferNew (as int64: capacity) as int64
```
- **Parâmetros**:
  - `capacity` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferNew` no domínio `LowLevelBufferContract`.

##### `op lowBufferFree`
```flux
op lowBufferFree (as int64: buf) as bool
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferFree` no domínio `LowLevelBufferContract`.

##### `op lowBufferLength`
```flux
op lowBufferLength (as int64: buf) as int64
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferLength` no domínio `LowLevelBufferContract`.

##### `op lowBufferCapacity`
```flux
op lowBufferCapacity (as int64: buf) as int64
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferCapacity` no domínio `LowLevelBufferContract`.

##### `op lowBufferWriteByte`
```flux
op lowBufferWriteByte (as int64: buf, as int64: val) as int64
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferWriteByte` no domínio `LowLevelBufferContract`.

##### `op lowBufferWriteHWord`
```flux
op lowBufferWriteHWord (as int64: buf, as int64: val) as int64
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferWriteHWord` no domínio `LowLevelBufferContract`.

##### `op lowBufferWriteWord`
```flux
op lowBufferWriteWord (as int64: buf, as int64: val) as int64
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferWriteWord` no domínio `LowLevelBufferContract`.

##### `op lowBufferWriteDWord`
```flux
op lowBufferWriteDWord (as int64: buf, as int64: val) as int64
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferWriteDWord` no domínio `LowLevelBufferContract`.

##### `op lowBufferReadByte`
```flux
op lowBufferReadByte (as int64: buf, as int64: offset) as int64
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `offset` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferReadByte` no domínio `LowLevelBufferContract`.

##### `op lowBufferReadHWord`
```flux
op lowBufferReadHWord (as int64: buf, as int64: offset) as int64
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `offset` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferReadHWord` no domínio `LowLevelBufferContract`.

##### `op lowBufferReadWord`
```flux
op lowBufferReadWord (as int64: buf, as int64: offset) as int64
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `offset` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferReadWord` no domínio `LowLevelBufferContract`.

##### `op lowBufferReadDWord`
```flux
op lowBufferReadDWord (as int64: buf, as int64: offset) as int64
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `offset` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferReadDWord` no domínio `LowLevelBufferContract`.

##### `op lowBufferToHex`
```flux
op lowBufferToHex (as int64: buf) as string
```
- **Parâmetros**:
  - `buf` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `string`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferToHex` no domínio `LowLevelBufferContract`.

##### `op lowBufferFromHex`
```flux
op lowBufferFromHex (as string: hex_str) as int64
```
- **Parâmetros**:
  - `hex_str` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowBufferFromHex` no domínio `LowLevelBufferContract`.

### 4.7 Contrato `LowLevelConstantsContract` (`LowLevelConstants.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `mask8` | `op mask8 () as int64` | `int64` |
| `mask16` | `op mask16 () as int64` | `int64` |
| `mask32` | `op mask32 () as int64` | `int64` |
| `mask64` | `op mask64 () as int64` | `int64` |
| `int8Min` | `op int8Min () as int64` | `int64` |
| `int8Max` | `op int8Max () as int64` | `int64` |
| `uint8Max` | `op uint8Max () as int64` | `int64` |
| `int16Min` | `op int16Min () as int64` | `int64` |
| `int16Max` | `op int16Max () as int64` | `int64` |
| `uint16Max` | `op uint16Max () as int64` | `int64` |
| `int32Min` | `op int32Min () as int64` | `int64` |
| `int32Max` | `op int32Max () as int64` | `int64` |
| `uint32Max` | `op uint32Max () as int64` | `int64` |
| `int64Min` | `op int64Min () as int64` | `int64` |
| `int64Max` | `op int64Max () as int64` | `int64` |
| `sizeByte` | `op sizeByte () as int64` | `int64` |
| `sizeHWord` | `op sizeHWord () as int64` | `int64` |
| `sizeWord` | `op sizeWord () as int64` | `int64` |
| `sizeDWord` | `op sizeDWord () as int64` | `int64` |
| `bitsByte` | `op bitsByte () as int64` | `int64` |
| `bitsHWord` | `op bitsHWord () as int64` | `int64` |
| `bitsWord` | `op bitsWord () as int64` | `int64` |
| `bitsDWord` | `op bitsDWord () as int64` | `int64` |
| `pageSize4K` | `op pageSize4K () as int64` | `int64` |
| `pageSizeHuge2M` | `op pageSizeHuge2M () as int64` | `int64` |
| `cacheLineSize` | `op cacheLineSize () as int64` | `int64` |
| `endianLittle` | `op endianLittle () as int64` | `int64` |
| `endianBig` | `op endianBig () as int64` | `int64` |

#### Ficha Técnica das Operações:

##### `op mask8`
```flux
op mask8 () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `mask8` no domínio `LowLevelConstantsContract`.

##### `op mask16`
```flux
op mask16 () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `mask16` no domínio `LowLevelConstantsContract`.

##### `op mask32`
```flux
op mask32 () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `mask32` no domínio `LowLevelConstantsContract`.

##### `op mask64`
```flux
op mask64 () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `mask64` no domínio `LowLevelConstantsContract`.

##### `op int8Min`
```flux
op int8Min () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `int8Min` no domínio `LowLevelConstantsContract`.

##### `op int8Max`
```flux
op int8Max () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `int8Max` no domínio `LowLevelConstantsContract`.

##### `op uint8Max`
```flux
op uint8Max () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `uint8Max` no domínio `LowLevelConstantsContract`.

##### `op int16Min`
```flux
op int16Min () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `int16Min` no domínio `LowLevelConstantsContract`.

##### `op int16Max`
```flux
op int16Max () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `int16Max` no domínio `LowLevelConstantsContract`.

##### `op uint16Max`
```flux
op uint16Max () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `uint16Max` no domínio `LowLevelConstantsContract`.

##### `op int32Min`
```flux
op int32Min () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `int32Min` no domínio `LowLevelConstantsContract`.

##### `op int32Max`
```flux
op int32Max () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `int32Max` no domínio `LowLevelConstantsContract`.

##### `op uint32Max`
```flux
op uint32Max () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `uint32Max` no domínio `LowLevelConstantsContract`.

##### `op int64Min`
```flux
op int64Min () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `int64Min` no domínio `LowLevelConstantsContract`.

##### `op int64Max`
```flux
op int64Max () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `int64Max` no domínio `LowLevelConstantsContract`.

##### `op sizeByte`
```flux
op sizeByte () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `sizeByte` no domínio `LowLevelConstantsContract`.

##### `op sizeHWord`
```flux
op sizeHWord () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `sizeHWord` no domínio `LowLevelConstantsContract`.

##### `op sizeWord`
```flux
op sizeWord () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `sizeWord` no domínio `LowLevelConstantsContract`.

##### `op sizeDWord`
```flux
op sizeDWord () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `sizeDWord` no domínio `LowLevelConstantsContract`.

##### `op bitsByte`
```flux
op bitsByte () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `bitsByte` no domínio `LowLevelConstantsContract`.

##### `op bitsHWord`
```flux
op bitsHWord () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `bitsHWord` no domínio `LowLevelConstantsContract`.

##### `op bitsWord`
```flux
op bitsWord () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `bitsWord` no domínio `LowLevelConstantsContract`.

##### `op bitsDWord`
```flux
op bitsDWord () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `bitsDWord` no domínio `LowLevelConstantsContract`.

##### `op pageSize4K`
```flux
op pageSize4K () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `pageSize4K` no domínio `LowLevelConstantsContract`.

##### `op pageSizeHuge2M`
```flux
op pageSizeHuge2M () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `pageSizeHuge2M` no domínio `LowLevelConstantsContract`.

##### `op cacheLineSize`
```flux
op cacheLineSize () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `cacheLineSize` no domínio `LowLevelConstantsContract`.

##### `op endianLittle`
```flux
op endianLittle () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `endianLittle` no domínio `LowLevelConstantsContract`.

##### `op endianBig`
```flux
op endianBig () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `endianBig` no domínio `LowLevelConstantsContract`.

### 4.8 Contrato `LowLevelCpuIntrinsicContract` (`LowLevelCpuIntrinsic.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowCpuCpuid` | `op lowCpuCpuid (as int64: leaf, as int64: subleaf, as rawptr: out_regs_ptr) as bool` | `bool` |
| `lowCpuCpuidReg` | `op lowCpuCpuidReg (as int64: leaf, as int64: subleaf, as int64: reg_idx) as int64` | `int64` |
| `lowCpuXgetbv` | `op lowCpuXgetbv (as int64: xcr) as int64` | `int64` |
| `lowCpuRdtsc` | `op lowCpuRdtsc () as int64` | `int64` |
| `lowCpuPause` | `op lowCpuPause () as bool` | `bool` |
| `lowCpuArm64Midr` | `op lowCpuArm64Midr () as int64` | `int64` |
| `lowCpuArm64Cntfrq` | `op lowCpuArm64Cntfrq () as int64` | `int64` |
| `lowCpuRiscvRdtime` | `op lowCpuRiscvRdtime () as int64` | `int64` |
| `lowCpuAuxval` | `op lowCpuAuxval (as int64: kind) as int64` | `int64` |
| `lowCpuFmaF64` | `op lowCpuFmaF64 (as float64: a, as float64: b, as float64: c) as float64` | `float64` |
| `lowCpuSqrtF64` | `op lowCpuSqrtF64 (as float64: x) as float64` | `float64` |
| `lowCpuTargetOs` | `op lowCpuTargetOs () as string` | `string` |
| `lowCpuTargetArch` | `op lowCpuTargetArch () as string` | `string` |

#### Ficha Técnica das Operações:

##### `op lowCpuCpuid`
```flux
op lowCpuCpuid (as int64: leaf, as int64: subleaf, as rawptr: out_regs_ptr) as bool
```
- **Parâmetros**:
  - `leaf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `subleaf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `out_regs_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuCpuid` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuCpuidReg`
```flux
op lowCpuCpuidReg (as int64: leaf, as int64: subleaf, as int64: reg_idx) as int64
```
- **Parâmetros**:
  - `leaf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `subleaf` (`int64`): Parâmetro de entrada para processamento da operação.
  - `reg_idx` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuCpuidReg` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuXgetbv`
```flux
op lowCpuXgetbv (as int64: xcr) as int64
```
- **Parâmetros**:
  - `xcr` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuXgetbv` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuRdtsc`
```flux
op lowCpuRdtsc () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuRdtsc` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuPause`
```flux
op lowCpuPause () as bool
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuPause` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuArm64Midr`
```flux
op lowCpuArm64Midr () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuArm64Midr` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuArm64Cntfrq`
```flux
op lowCpuArm64Cntfrq () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuArm64Cntfrq` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuRiscvRdtime`
```flux
op lowCpuRiscvRdtime () as int64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuRiscvRdtime` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuAuxval`
```flux
op lowCpuAuxval (as int64: kind) as int64
```
- **Parâmetros**:
  - `kind` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuAuxval` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuFmaF64`
```flux
op lowCpuFmaF64 (as float64: a, as float64: b, as float64: c) as float64
```
- **Parâmetros**:
  - `a` (`float64`): Parâmetro de entrada para processamento da operação.
  - `b` (`float64`): Parâmetro de entrada para processamento da operação.
  - `c` (`float64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `float64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuFmaF64` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuSqrtF64`
```flux
op lowCpuSqrtF64 (as float64: x) as float64
```
- **Parâmetros**:
  - `x` (`float64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `float64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuSqrtF64` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuTargetOs`
```flux
op lowCpuTargetOs () as string
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `string`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuTargetOs` no domínio `LowLevelCpuIntrinsicContract`.

##### `op lowCpuTargetArch`
```flux
op lowCpuTargetArch () as string
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `string`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowCpuTargetArch` no domínio `LowLevelCpuIntrinsicContract`.

### 4.9 Contrato `LowLevelEndiannessContract` (`LowLevelEndianness.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowIsLittleEndian` | `op lowIsLittleEndian () as bool` | `bool` |
| `lowByteSwap16` | `op lowByteSwap16 (as int64: v) as int64` | `int64` |
| `lowByteSwap32` | `op lowByteSwap32 (as int64: v) as int64` | `int64` |
| `lowByteSwap64` | `op lowByteSwap64 (as int64: v) as int64` | `int64` |
| `lowHostToNetwork16` | `op lowHostToNetwork16 (as int64: v) as int64` | `int64` |
| `lowNetworkToHost16` | `op lowNetworkToHost16 (as int64: v) as int64` | `int64` |
| `lowHostToNetwork32` | `op lowHostToNetwork32 (as int64: v) as int64` | `int64` |
| `lowNetworkToHost32` | `op lowNetworkToHost32 (as int64: v) as int64` | `int64` |
| `lowHostToNetwork64` | `op lowHostToNetwork64 (as int64: v) as int64` | `int64` |
| `lowNetworkToHost64` | `op lowNetworkToHost64 (as int64: v) as int64` | `int64` |

#### Ficha Técnica das Operações:

##### `op lowIsLittleEndian`
```flux
op lowIsLittleEndian () as bool
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowIsLittleEndian` no domínio `LowLevelEndiannessContract`.

##### `op lowByteSwap16`
```flux
op lowByteSwap16 (as int64: v) as int64
```
- **Parâmetros**:
  - `v` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowByteSwap16` no domínio `LowLevelEndiannessContract`.

##### `op lowByteSwap32`
```flux
op lowByteSwap32 (as int64: v) as int64
```
- **Parâmetros**:
  - `v` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowByteSwap32` no domínio `LowLevelEndiannessContract`.

##### `op lowByteSwap64`
```flux
op lowByteSwap64 (as int64: v) as int64
```
- **Parâmetros**:
  - `v` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowByteSwap64` no domínio `LowLevelEndiannessContract`.

##### `op lowHostToNetwork16`
```flux
op lowHostToNetwork16 (as int64: v) as int64
```
- **Parâmetros**:
  - `v` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowHostToNetwork16` no domínio `LowLevelEndiannessContract`.

##### `op lowNetworkToHost16`
```flux
op lowNetworkToHost16 (as int64: v) as int64
```
- **Parâmetros**:
  - `v` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowNetworkToHost16` no domínio `LowLevelEndiannessContract`.

##### `op lowHostToNetwork32`
```flux
op lowHostToNetwork32 (as int64: v) as int64
```
- **Parâmetros**:
  - `v` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowHostToNetwork32` no domínio `LowLevelEndiannessContract`.

##### `op lowNetworkToHost32`
```flux
op lowNetworkToHost32 (as int64: v) as int64
```
- **Parâmetros**:
  - `v` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowNetworkToHost32` no domínio `LowLevelEndiannessContract`.

##### `op lowHostToNetwork64`
```flux
op lowHostToNetwork64 (as int64: v) as int64
```
- **Parâmetros**:
  - `v` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowHostToNetwork64` no domínio `LowLevelEndiannessContract`.

##### `op lowNetworkToHost64`
```flux
op lowNetworkToHost64 (as int64: v) as int64
```
- **Parâmetros**:
  - `v` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowNetworkToHost64` no domínio `LowLevelEndiannessContract`.

### 4.10 Contrato `LowLevelMemoryAccessContract` (`LowLevelMemoryAccess.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowMemoryInit` | `op lowMemoryInit (as int64: size_bytes) as int64` | `int64` |
| `lowMemoryFree` | `op lowMemoryFree (as int64: mem) as bool` | `bool` |
| `lowMemoryPtr` | `op lowMemoryPtr (as int64: mem) as int64` | `int64` |
| `lowMemoryPeekByte` | `op lowMemoryPeekByte (as int64: mem, as int64: address) as int64` | `int64` |
| `lowMemoryPokeByte` | `op lowMemoryPokeByte (as int64: mem, as int64: address, as int64: value) as int64` | `int64` |
| `lowMemoryPeekHWord` | `op lowMemoryPeekHWord (as int64: mem, as int64: address) as int64` | `int64` |
| `lowMemoryPokeHWord` | `op lowMemoryPokeHWord (as int64: mem, as int64: address, as int64: value) as int64` | `int64` |
| `lowMemoryPeekWord` | `op lowMemoryPeekWord (as int64: mem, as int64: address) as int64` | `int64` |
| `lowMemoryPokeWord` | `op lowMemoryPokeWord (as int64: mem, as int64: address, as int64: value) as int64` | `int64` |
| `lowMemoryPeekDWord` | `op lowMemoryPeekDWord (as int64: mem, as int64: address) as int64` | `int64` |
| `lowMemoryPokeDWord` | `op lowMemoryPokeDWord (as int64: mem, as int64: address, as int64: value) as int64` | `int64` |
| `lowByteGet` | `op lowByteGet (as int64: value, as int64: byte_index) as int64` | `int64` |
| `lowByteSet` | `op lowByteSet (as int64: value, as int64: byte_index, as int64: byte_val) as int64` | `int64` |
| `lowHWordGet` | `op lowHWordGet (as int64: value, as int64: hword_index) as int64` | `int64` |
| `lowWordGet` | `op lowWordGet (as int64: value, as int64: word_index) as int64` | `int64` |
| `lowMakeHWord` | `op lowMakeHWord (as int64: b0, as int64: b1) as int64` | `int64` |
| `lowMakeWord` | `op lowMakeWord (as int64: b0, as int64: b1, as int64: b2, as int64: b3) as int64` | `int64` |
| `lowMakeDWord` | `op lowMakeDWord (as int64: w0, as int64: w1) as int64` | `int64` |

#### Ficha Técnica das Operações:

##### `op lowMemoryInit`
```flux
op lowMemoryInit (as int64: size_bytes) as int64
```
- **Parâmetros**:
  - `size_bytes` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryInit` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMemoryFree`
```flux
op lowMemoryFree (as int64: mem) as bool
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryFree` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMemoryPtr`
```flux
op lowMemoryPtr (as int64: mem) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryPtr` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMemoryPeekByte`
```flux
op lowMemoryPeekByte (as int64: mem, as int64: address) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryPeekByte` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMemoryPokeByte`
```flux
op lowMemoryPokeByte (as int64: mem, as int64: address, as int64: value) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryPokeByte` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMemoryPeekHWord`
```flux
op lowMemoryPeekHWord (as int64: mem, as int64: address) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryPeekHWord` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMemoryPokeHWord`
```flux
op lowMemoryPokeHWord (as int64: mem, as int64: address, as int64: value) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryPokeHWord` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMemoryPeekWord`
```flux
op lowMemoryPeekWord (as int64: mem, as int64: address) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryPeekWord` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMemoryPokeWord`
```flux
op lowMemoryPokeWord (as int64: mem, as int64: address, as int64: value) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryPokeWord` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMemoryPeekDWord`
```flux
op lowMemoryPeekDWord (as int64: mem, as int64: address) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryPeekDWord` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMemoryPokeDWord`
```flux
op lowMemoryPokeDWord (as int64: mem, as int64: address, as int64: value) as int64
```
- **Parâmetros**:
  - `mem` (`int64`): Parâmetro de entrada para processamento da operação.
  - `address` (`int64`): Parâmetro de entrada para processamento da operação.
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMemoryPokeDWord` no domínio `LowLevelMemoryAccessContract`.

##### `op lowByteGet`
```flux
op lowByteGet (as int64: value, as int64: byte_index) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `byte_index` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowByteGet` no domínio `LowLevelMemoryAccessContract`.

##### `op lowByteSet`
```flux
op lowByteSet (as int64: value, as int64: byte_index, as int64: byte_val) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `byte_index` (`int64`): Parâmetro de entrada para processamento da operação.
  - `byte_val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowByteSet` no domínio `LowLevelMemoryAccessContract`.

##### `op lowHWordGet`
```flux
op lowHWordGet (as int64: value, as int64: hword_index) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `hword_index` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowHWordGet` no domínio `LowLevelMemoryAccessContract`.

##### `op lowWordGet`
```flux
op lowWordGet (as int64: value, as int64: word_index) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `word_index` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowWordGet` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMakeHWord`
```flux
op lowMakeHWord (as int64: b0, as int64: b1) as int64
```
- **Parâmetros**:
  - `b0` (`int64`): Parâmetro de entrada para processamento da operação.
  - `b1` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMakeHWord` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMakeWord`
```flux
op lowMakeWord (as int64: b0, as int64: b1, as int64: b2, as int64: b3) as int64
```
- **Parâmetros**:
  - `b0` (`int64`): Parâmetro de entrada para processamento da operação.
  - `b1` (`int64`): Parâmetro de entrada para processamento da operação.
  - `b2` (`int64`): Parâmetro de entrada para processamento da operação.
  - `b3` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMakeWord` no domínio `LowLevelMemoryAccessContract`.

##### `op lowMakeDWord`
```flux
op lowMakeDWord (as int64: w0, as int64: w1) as int64
```
- **Parâmetros**:
  - `w0` (`int64`): Parâmetro de entrada para processamento da operação.
  - `w1` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowMakeDWord` no domínio `LowLevelMemoryAccessContract`.

### 4.11 Contrato `LowLevelPolyglotContract` (`LowLevelPolyglot.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowPolySupportedLanguages` | `op lowPolySupportedLanguages () as list of string` | `list of string` |
| `lowPolyHasToolchain` | `op lowPolyHasToolchain (as string: lang) as bool` | `bool` |
| `lowPolyOpenSharedLib` | `op lowPolyOpenSharedLib (as string: path) as int64` | `int64` |
| `lowPolyResolveSymbol` | `op lowPolyResolveSymbol (as int64: lib_handle, as string: sym_name) as rawptr` | `rawptr` |
| `lowPolyCloseSharedLib` | `op lowPolyCloseSharedLib (as int64: lib_handle) as bool` | `bool` |
| `lowPolyLastError` | `op lowPolyLastError () as string` | `string` |

#### Ficha Técnica das Operações:

##### `op lowPolySupportedLanguages`
```flux
op lowPolySupportedLanguages () as list of string
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `list of string`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowPolySupportedLanguages` no domínio `LowLevelPolyglotContract`.

##### `op lowPolyHasToolchain`
```flux
op lowPolyHasToolchain (as string: lang) as bool
```
- **Parâmetros**:
  - `lang` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowPolyHasToolchain` no domínio `LowLevelPolyglotContract`.

##### `op lowPolyOpenSharedLib`
```flux
op lowPolyOpenSharedLib (as string: path) as int64
```
- **Parâmetros**:
  - `path` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowPolyOpenSharedLib` no domínio `LowLevelPolyglotContract`.

##### `op lowPolyResolveSymbol`
```flux
op lowPolyResolveSymbol (as int64: lib_handle, as string: sym_name) as rawptr
```
- **Parâmetros**:
  - `lib_handle` (`int64`): Parâmetro de entrada para processamento da operação.
  - `sym_name` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowPolyResolveSymbol` no domínio `LowLevelPolyglotContract`.

##### `op lowPolyCloseSharedLib`
```flux
op lowPolyCloseSharedLib (as int64: lib_handle) as bool
```
- **Parâmetros**:
  - `lib_handle` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowPolyCloseSharedLib` no domínio `LowLevelPolyglotContract`.

##### `op lowPolyLastError`
```flux
op lowPolyLastError () as string
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `string`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowPolyLastError` no domínio `LowLevelPolyglotContract`.

### 4.12 Contrato `LowLevelRawMemContract` (`LowLevelRawMem.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowRawNull` | `op lowRawNull () as rawptr` | `rawptr` |
| `lowRawIsNull` | `op lowRawIsNull (as rawptr: p) as bool` | `bool` |
| `lowRawFromAddr` | `op lowRawFromAddr (as int64: addr) as rawptr` | `rawptr` |
| `lowRawToAddr` | `op lowRawToAddr (as rawptr: p) as int64` | `int64` |
| `lowRawAdd` | `op lowRawAdd (as rawptr: p, as int64: offset_bytes) as rawptr` | `rawptr` |
| `lowRawDiff` | `op lowRawDiff (as rawptr: a, as rawptr: b) as int64` | `int64` |
| `lowRawAlloc` | `op lowRawAlloc (as int64: size_bytes) as rawptr` | `rawptr` |
| `lowRawAllocZeroed` | `op lowRawAllocZeroed (as int64: size_bytes) as rawptr` | `rawptr` |
| `lowRawAllocAligned` | `op lowRawAllocAligned (as int64: size_bytes, as int64: align_bytes) as rawptr` | `rawptr` |
| `lowRawRealloc` | `op lowRawRealloc (as rawptr: p, as int64: new_size) as rawptr` | `rawptr` |
| `lowRawFree` | `op lowRawFree (as rawptr: p) as bool` | `bool` |
| `lowRawLoadU8` | `op lowRawLoadU8 (as rawptr: p) as int64` | `int64` |
| `lowRawLoadI8` | `op lowRawLoadI8 (as rawptr: p) as int64` | `int64` |
| `lowRawLoadU16` | `op lowRawLoadU16 (as rawptr: p) as int64` | `int64` |
| `lowRawLoadI16` | `op lowRawLoadI16 (as rawptr: p) as int64` | `int64` |
| `lowRawLoadU32` | `op lowRawLoadU32 (as rawptr: p) as int64` | `int64` |
| `lowRawLoadI32` | `op lowRawLoadI32 (as rawptr: p) as int64` | `int64` |
| `lowRawLoadU64` | `op lowRawLoadU64 (as rawptr: p) as int64` | `int64` |
| `lowRawLoadI64` | `op lowRawLoadI64 (as rawptr: p) as int64` | `int64` |
| `lowRawLoadF32` | `op lowRawLoadF32 (as rawptr: p) as float64` | `float64` |
| `lowRawLoadF64` | `op lowRawLoadF64 (as rawptr: p) as float64` | `float64` |
| `lowRawLoadPtr` | `op lowRawLoadPtr (as rawptr: p) as rawptr` | `rawptr` |
| `lowRawStoreU8` | `op lowRawStoreU8 (as rawptr: p, as int64: val) as bool` | `bool` |
| `lowRawStoreI8` | `op lowRawStoreI8 (as rawptr: p, as int64: val) as bool` | `bool` |
| `lowRawStoreU16` | `op lowRawStoreU16 (as rawptr: p, as int64: val) as bool` | `bool` |
| `lowRawStoreI16` | `op lowRawStoreI16 (as rawptr: p, as int64: val) as bool` | `bool` |
| `lowRawStoreU32` | `op lowRawStoreU32 (as rawptr: p, as int64: val) as bool` | `bool` |
| `lowRawStoreI32` | `op lowRawStoreI32 (as rawptr: p, as int64: val) as bool` | `bool` |
| `lowRawStoreU64` | `op lowRawStoreU64 (as rawptr: p, as int64: val) as bool` | `bool` |
| `lowRawStoreI64` | `op lowRawStoreI64 (as rawptr: p, as int64: val) as bool` | `bool` |
| `lowRawStoreF32` | `op lowRawStoreF32 (as rawptr: p, as float64: val) as bool` | `bool` |
| `lowRawStoreF64` | `op lowRawStoreF64 (as rawptr: p, as float64: val) as bool` | `bool` |
| `lowRawStorePtr` | `op lowRawStorePtr (as rawptr: p, as rawptr: val) as bool` | `bool` |
| `lowRawMemcpy` | `op lowRawMemcpy (as rawptr: dst, as rawptr: src, as int64: count) as int64` | `int64` |
| `lowRawMemmove` | `op lowRawMemmove (as rawptr: dst, as rawptr: src, as int64: count) as int64` | `int64` |
| `lowRawMemset` | `op lowRawMemset (as rawptr: dst, as int64: byte_val, as int64: count) as int64` | `int64` |
| `lowRawMemcmp` | `op lowRawMemcmp (as rawptr: a, as rawptr: b, as int64: count) as int64` | `int64` |
| `lowRawReadCstr` | `op lowRawReadCstr (as rawptr: p) as string` | `string` |
| `lowRawAllocCstr` | `op lowRawAllocCstr (as string: s) as rawptr` | `rawptr` |
| `lowRawStrPtr` | `op lowRawStrPtr (as string: s) as rawptr` | `rawptr` |
| `lowRawCall0` | `op lowRawCall0 (as rawptr: fn_ptr) as int64` | `int64` |
| `lowRawCall1` | `op lowRawCall1 (as rawptr: fn_ptr, as int64: a0) as int64` | `int64` |
| `lowRawCall2` | `op lowRawCall2 (as rawptr: fn_ptr, as int64: a0, as int64: a1) as int64` | `int64` |
| `lowRawCall3` | `op lowRawCall3 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2) as int64` | `int64` |
| `lowRawCall4` | `op lowRawCall4 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2, as int64: a3) as int64` | `int64` |
| `lowRawCall5` | `op lowRawCall5 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2, as int64: a3, as int64: a4) as int64` | `int64` |
| `lowRawCall6` | `op lowRawCall6 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2, as int64: a3, as int64: a4, as int64: a5) as int64` | `int64` |

#### Ficha Técnica das Operações:

##### `op lowRawNull`
```flux
op lowRawNull () as rawptr
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawNull` no domínio `LowLevelRawMemContract`.

##### `op lowRawIsNull`
```flux
op lowRawIsNull (as rawptr: p) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawIsNull` no domínio `LowLevelRawMemContract`.

##### `op lowRawFromAddr`
```flux
op lowRawFromAddr (as int64: addr) as rawptr
```
- **Parâmetros**:
  - `addr` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawFromAddr` no domínio `LowLevelRawMemContract`.

##### `op lowRawToAddr`
```flux
op lowRawToAddr (as rawptr: p) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawToAddr` no domínio `LowLevelRawMemContract`.

##### `op lowRawAdd`
```flux
op lowRawAdd (as rawptr: p, as int64: offset_bytes) as rawptr
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `offset_bytes` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawAdd` no domínio `LowLevelRawMemContract`.

##### `op lowRawDiff`
```flux
op lowRawDiff (as rawptr: a, as rawptr: b) as int64
```
- **Parâmetros**:
  - `a` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `b` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawDiff` no domínio `LowLevelRawMemContract`.

##### `op lowRawAlloc`
```flux
op lowRawAlloc (as int64: size_bytes) as rawptr
```
- **Parâmetros**:
  - `size_bytes` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawAlloc` no domínio `LowLevelRawMemContract`.

##### `op lowRawAllocZeroed`
```flux
op lowRawAllocZeroed (as int64: size_bytes) as rawptr
```
- **Parâmetros**:
  - `size_bytes` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawAllocZeroed` no domínio `LowLevelRawMemContract`.

##### `op lowRawAllocAligned`
```flux
op lowRawAllocAligned (as int64: size_bytes, as int64: align_bytes) as rawptr
```
- **Parâmetros**:
  - `size_bytes` (`int64`): Parâmetro de entrada para processamento da operação.
  - `align_bytes` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawAllocAligned` no domínio `LowLevelRawMemContract`.

##### `op lowRawRealloc`
```flux
op lowRawRealloc (as rawptr: p, as int64: new_size) as rawptr
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `new_size` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawRealloc` no domínio `LowLevelRawMemContract`.

##### `op lowRawFree`
```flux
op lowRawFree (as rawptr: p) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawFree` no domínio `LowLevelRawMemContract`.

##### `op lowRawLoadU8`
```flux
op lowRawLoadU8 (as rawptr: p) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawLoadU8` no domínio `LowLevelRawMemContract`.

##### `op lowRawLoadI8`
```flux
op lowRawLoadI8 (as rawptr: p) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawLoadI8` no domínio `LowLevelRawMemContract`.

##### `op lowRawLoadU16`
```flux
op lowRawLoadU16 (as rawptr: p) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawLoadU16` no domínio `LowLevelRawMemContract`.

##### `op lowRawLoadI16`
```flux
op lowRawLoadI16 (as rawptr: p) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawLoadI16` no domínio `LowLevelRawMemContract`.

##### `op lowRawLoadU32`
```flux
op lowRawLoadU32 (as rawptr: p) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawLoadU32` no domínio `LowLevelRawMemContract`.

##### `op lowRawLoadI32`
```flux
op lowRawLoadI32 (as rawptr: p) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawLoadI32` no domínio `LowLevelRawMemContract`.

##### `op lowRawLoadU64`
```flux
op lowRawLoadU64 (as rawptr: p) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawLoadU64` no domínio `LowLevelRawMemContract`.

##### `op lowRawLoadI64`
```flux
op lowRawLoadI64 (as rawptr: p) as int64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawLoadI64` no domínio `LowLevelRawMemContract`.

##### `op lowRawLoadF32`
```flux
op lowRawLoadF32 (as rawptr: p) as float64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `float64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawLoadF32` no domínio `LowLevelRawMemContract`.

##### `op lowRawLoadF64`
```flux
op lowRawLoadF64 (as rawptr: p) as float64
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `float64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawLoadF64` no domínio `LowLevelRawMemContract`.

##### `op lowRawLoadPtr`
```flux
op lowRawLoadPtr (as rawptr: p) as rawptr
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawLoadPtr` no domínio `LowLevelRawMemContract`.

##### `op lowRawStoreU8`
```flux
op lowRawStoreU8 (as rawptr: p, as int64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStoreU8` no domínio `LowLevelRawMemContract`.

##### `op lowRawStoreI8`
```flux
op lowRawStoreI8 (as rawptr: p, as int64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStoreI8` no domínio `LowLevelRawMemContract`.

##### `op lowRawStoreU16`
```flux
op lowRawStoreU16 (as rawptr: p, as int64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStoreU16` no domínio `LowLevelRawMemContract`.

##### `op lowRawStoreI16`
```flux
op lowRawStoreI16 (as rawptr: p, as int64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStoreI16` no domínio `LowLevelRawMemContract`.

##### `op lowRawStoreU32`
```flux
op lowRawStoreU32 (as rawptr: p, as int64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStoreU32` no domínio `LowLevelRawMemContract`.

##### `op lowRawStoreI32`
```flux
op lowRawStoreI32 (as rawptr: p, as int64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStoreI32` no domínio `LowLevelRawMemContract`.

##### `op lowRawStoreU64`
```flux
op lowRawStoreU64 (as rawptr: p, as int64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStoreU64` no domínio `LowLevelRawMemContract`.

##### `op lowRawStoreI64`
```flux
op lowRawStoreI64 (as rawptr: p, as int64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStoreI64` no domínio `LowLevelRawMemContract`.

##### `op lowRawStoreF32`
```flux
op lowRawStoreF32 (as rawptr: p, as float64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`float64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStoreF32` no domínio `LowLevelRawMemContract`.

##### `op lowRawStoreF64`
```flux
op lowRawStoreF64 (as rawptr: p, as float64: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`float64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStoreF64` no domínio `LowLevelRawMemContract`.

##### `op lowRawStorePtr`
```flux
op lowRawStorePtr (as rawptr: p, as rawptr: val) as bool
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStorePtr` no domínio `LowLevelRawMemContract`.

##### `op lowRawMemcpy`
```flux
op lowRawMemcpy (as rawptr: dst, as rawptr: src, as int64: count) as int64
```
- **Parâmetros**:
  - `dst` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `src` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawMemcpy` no domínio `LowLevelRawMemContract`.

##### `op lowRawMemmove`
```flux
op lowRawMemmove (as rawptr: dst, as rawptr: src, as int64: count) as int64
```
- **Parâmetros**:
  - `dst` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `src` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawMemmove` no domínio `LowLevelRawMemContract`.

##### `op lowRawMemset`
```flux
op lowRawMemset (as rawptr: dst, as int64: byte_val, as int64: count) as int64
```
- **Parâmetros**:
  - `dst` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `byte_val` (`int64`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawMemset` no domínio `LowLevelRawMemContract`.

##### `op lowRawMemcmp`
```flux
op lowRawMemcmp (as rawptr: a, as rawptr: b, as int64: count) as int64
```
- **Parâmetros**:
  - `a` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `b` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawMemcmp` no domínio `LowLevelRawMemContract`.

##### `op lowRawReadCstr`
```flux
op lowRawReadCstr (as rawptr: p) as string
```
- **Parâmetros**:
  - `p` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `string`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawReadCstr` no domínio `LowLevelRawMemContract`.

##### `op lowRawAllocCstr`
```flux
op lowRawAllocCstr (as string: s) as rawptr
```
- **Parâmetros**:
  - `s` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawAllocCstr` no domínio `LowLevelRawMemContract`.

##### `op lowRawStrPtr`
```flux
op lowRawStrPtr (as string: s) as rawptr
```
- **Parâmetros**:
  - `s` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawStrPtr` no domínio `LowLevelRawMemContract`.

##### `op lowRawCall0`
```flux
op lowRawCall0 (as rawptr: fn_ptr) as int64
```
- **Parâmetros**:
  - `fn_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawCall0` no domínio `LowLevelRawMemContract`.

##### `op lowRawCall1`
```flux
op lowRawCall1 (as rawptr: fn_ptr, as int64: a0) as int64
```
- **Parâmetros**:
  - `fn_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `a0` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawCall1` no domínio `LowLevelRawMemContract`.

##### `op lowRawCall2`
```flux
op lowRawCall2 (as rawptr: fn_ptr, as int64: a0, as int64: a1) as int64
```
- **Parâmetros**:
  - `fn_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `a0` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a1` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawCall2` no domínio `LowLevelRawMemContract`.

##### `op lowRawCall3`
```flux
op lowRawCall3 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2) as int64
```
- **Parâmetros**:
  - `fn_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `a0` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a1` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a2` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawCall3` no domínio `LowLevelRawMemContract`.

##### `op lowRawCall4`
```flux
op lowRawCall4 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2, as int64: a3) as int64
```
- **Parâmetros**:
  - `fn_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `a0` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a1` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a2` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a3` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawCall4` no domínio `LowLevelRawMemContract`.

##### `op lowRawCall5`
```flux
op lowRawCall5 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2, as int64: a3, as int64: a4) as int64
```
- **Parâmetros**:
  - `fn_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `a0` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a1` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a2` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a3` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a4` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawCall5` no domínio `LowLevelRawMemContract`.

##### `op lowRawCall6`
```flux
op lowRawCall6 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2, as int64: a3, as int64: a4, as int64: a5) as int64
```
- **Parâmetros**:
  - `fn_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `a0` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a1` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a2` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a3` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a4` (`int64`): Parâmetro de entrada para processamento da operação.
  - `a5` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRawCall6` no domínio `LowLevelRawMemContract`.

### 4.13 Contrato `LowLevelShiftRotateContract` (`LowLevelShiftRotate.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowShiftLeft` | `op lowShiftLeft (as int64: value, as int64: bits) as int64` | `int64` |
| `lowShiftRight` | `op lowShiftRight (as int64: value, as int64: bits) as int64` | `int64` |
| `lowShiftRightLogical` | `op lowShiftRightLogical (as int64: value, as int64: bits) as int64` | `int64` |
| `lowRotateLeft` | `op lowRotateLeft (as int64: value, as int64: bits, as int64: width) as int64` | `int64` |
| `lowRotateRight` | `op lowRotateRight (as int64: value, as int64: bits, as int64: width) as int64` | `int64` |
| `lowRotateLeft64` | `op lowRotateLeft64 (as int64: value, as int64: bits) as int64` | `int64` |
| `lowRotateRight64` | `op lowRotateRight64 (as int64: value, as int64: bits) as int64` | `int64` |
| `lowRotateLeft32` | `op lowRotateLeft32 (as int64: value, as int64: bits) as int64` | `int64` |
| `lowRotateRight32` | `op lowRotateRight32 (as int64: value, as int64: bits) as int64` | `int64` |

#### Ficha Técnica das Operações:

##### `op lowShiftLeft`
```flux
op lowShiftLeft (as int64: value, as int64: bits) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bits` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowShiftLeft` no domínio `LowLevelShiftRotateContract`.

##### `op lowShiftRight`
```flux
op lowShiftRight (as int64: value, as int64: bits) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bits` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowShiftRight` no domínio `LowLevelShiftRotateContract`.

##### `op lowShiftRightLogical`
```flux
op lowShiftRightLogical (as int64: value, as int64: bits) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bits` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowShiftRightLogical` no domínio `LowLevelShiftRotateContract`.

##### `op lowRotateLeft`
```flux
op lowRotateLeft (as int64: value, as int64: bits, as int64: width) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bits` (`int64`): Parâmetro de entrada para processamento da operação.
  - `width` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRotateLeft` no domínio `LowLevelShiftRotateContract`.

##### `op lowRotateRight`
```flux
op lowRotateRight (as int64: value, as int64: bits, as int64: width) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bits` (`int64`): Parâmetro de entrada para processamento da operação.
  - `width` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRotateRight` no domínio `LowLevelShiftRotateContract`.

##### `op lowRotateLeft64`
```flux
op lowRotateLeft64 (as int64: value, as int64: bits) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bits` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRotateLeft64` no domínio `LowLevelShiftRotateContract`.

##### `op lowRotateRight64`
```flux
op lowRotateRight64 (as int64: value, as int64: bits) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bits` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRotateRight64` no domínio `LowLevelShiftRotateContract`.

##### `op lowRotateLeft32`
```flux
op lowRotateLeft32 (as int64: value, as int64: bits) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bits` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRotateLeft32` no domínio `LowLevelShiftRotateContract`.

##### `op lowRotateRight32`
```flux
op lowRotateRight32 (as int64: value, as int64: bits) as int64
```
- **Parâmetros**:
  - `value` (`int64`): Parâmetro de entrada para processamento da operação.
  - `bits` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowRotateRight32` no domínio `LowLevelShiftRotateContract`.

### 4.14 Contrato `LowLevelSysLibcContract` [`extern "C" from "libc"`] (`LowLevelSysLibc.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `libcMalloc` | `op libcMalloc = "malloc" (as int64: size) as rawptr` | `rawptr` |
| `libcCalloc` | `op libcCalloc = "calloc" (as int64: count, as int64: size) as rawptr` | `rawptr` |
| `libcRealloc` | `op libcRealloc = "realloc" (as rawptr: ptr, as int64: new_size) as rawptr` | `rawptr` |
| `libcFree` | `op libcFree = "free" (as rawptr: ptr) as void` | `void` |
| `libcStrlen` | `op libcStrlen = "strlen" (as string: s) as int64` | `int64` |
| `libcStrcmp` | `op libcStrcmp = "strcmp" (as string: a, as string: b) as int32` | `int32` |
| `libcMemcpy` | `op libcMemcpy = "memcpy" (as rawptr: dst, as rawptr: src, as int64: count) as rawptr` | `rawptr` |
| `libcMemmove` | `op libcMemmove = "memmove" (as rawptr: dst, as rawptr: src, as int64: count) as rawptr` | `rawptr` |
| `libcMemset` | `op libcMemset = "memset" (as rawptr: dst, as int32: val, as int64: count) as rawptr` | `rawptr` |
| `libcMemcmp` | `op libcMemcmp = "memcmp" (as rawptr: a, as rawptr: b, as int64: count) as int32` | `int32` |
| `libcAbs` | `op libcAbs = "abs" (as int32: x) as int32` | `int32` |
| `libcPuts` | `op libcPuts = "puts" (as string: s) as int32` | `int32` |
| `libcPrintf` | `op libcPrintf = "printf" (as string: fmt, ...) as int32` | `int32` |
| `libcSnprintf` | `op libcSnprintf = "snprintf" (as rawptr: dst, as int64: size, as string: fmt, ...) as int32` | `int32` |
| `libcFflush` | `op libcFflush = "fflush" (as rawptr: stream) as int32` | `int32` |
| `libcGetenv` | `op libcGetenv = "getenv" (as string: name) as rawptr` | `rawptr` |
| `libcExit` | `op libcExit = "exit" (as int32: status) as void` | `void` |

#### Ficha Técnica das Operações:

##### `op libcMalloc`
```flux
op libcMalloc = "malloc" (as int64: size) as rawptr
```
- **Parâmetros**:
  - `size` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `malloc` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcMalloc` no domínio `LowLevelSysLibcContract`.

##### `op libcCalloc`
```flux
op libcCalloc = "calloc" (as int64: count, as int64: size) as rawptr
```
- **Parâmetros**:
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
  - `size` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `calloc` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcCalloc` no domínio `LowLevelSysLibcContract`.

##### `op libcRealloc`
```flux
op libcRealloc = "realloc" (as rawptr: ptr, as int64: new_size) as rawptr
```
- **Parâmetros**:
  - `ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `new_size` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `realloc` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcRealloc` no domínio `LowLevelSysLibcContract`.

##### `op libcFree`
```flux
op libcFree = "free" (as rawptr: ptr) as void
```
- **Parâmetros**:
  - `ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `void`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `free` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcFree` no domínio `LowLevelSysLibcContract`.

##### `op libcStrlen`
```flux
op libcStrlen = "strlen" (as string: s) as int64
```
- **Parâmetros**:
  - `s` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `strlen` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcStrlen` no domínio `LowLevelSysLibcContract`.

##### `op libcStrcmp`
```flux
op libcStrcmp = "strcmp" (as string: a, as string: b) as int32
```
- **Parâmetros**:
  - `a` (`string`): Parâmetro de entrada para processamento da operação.
  - `b` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `strcmp` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcStrcmp` no domínio `LowLevelSysLibcContract`.

##### `op libcMemcpy`
```flux
op libcMemcpy = "memcpy" (as rawptr: dst, as rawptr: src, as int64: count) as rawptr
```
- **Parâmetros**:
  - `dst` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `src` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `memcpy` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcMemcpy` no domínio `LowLevelSysLibcContract`.

##### `op libcMemmove`
```flux
op libcMemmove = "memmove" (as rawptr: dst, as rawptr: src, as int64: count) as rawptr
```
- **Parâmetros**:
  - `dst` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `src` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `memmove` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcMemmove` no domínio `LowLevelSysLibcContract`.

##### `op libcMemset`
```flux
op libcMemset = "memset" (as rawptr: dst, as int32: val, as int64: count) as rawptr
```
- **Parâmetros**:
  - `dst` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `val` (`int32`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `memset` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcMemset` no domínio `LowLevelSysLibcContract`.

##### `op libcMemcmp`
```flux
op libcMemcmp = "memcmp" (as rawptr: a, as rawptr: b, as int64: count) as int32
```
- **Parâmetros**:
  - `a` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `b` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `memcmp` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcMemcmp` no domínio `LowLevelSysLibcContract`.

##### `op libcAbs`
```flux
op libcAbs = "abs" (as int32: x) as int32
```
- **Parâmetros**:
  - `x` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `abs` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcAbs` no domínio `LowLevelSysLibcContract`.

##### `op libcPuts`
```flux
op libcPuts = "puts" (as string: s) as int32
```
- **Parâmetros**:
  - `s` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `puts` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcPuts` no domínio `LowLevelSysLibcContract`.

##### `op libcPrintf`
```flux
op libcPrintf = "printf" (as string: fmt, ...) as int32
```
- **Parâmetros**:
  - `fmt` (`string`): Parâmetro de entrada para processamento da operação.
  - `...` (`varargs`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `printf` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcPrintf` no domínio `LowLevelSysLibcContract`.

##### `op libcSnprintf`
```flux
op libcSnprintf = "snprintf" (as rawptr: dst, as int64: size, as string: fmt, ...) as int32
```
- **Parâmetros**:
  - `dst` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `size` (`int64`): Parâmetro de entrada para processamento da operação.
  - `fmt` (`string`): Parâmetro de entrada para processamento da operação.
  - `...` (`varargs`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `snprintf` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcSnprintf` no domínio `LowLevelSysLibcContract`.

##### `op libcFflush`
```flux
op libcFflush = "fflush" (as rawptr: stream) as int32
```
- **Parâmetros**:
  - `stream` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `fflush` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcFflush` no domínio `LowLevelSysLibcContract`.

##### `op libcGetenv`
```flux
op libcGetenv = "getenv" (as string: name) as rawptr
```
- **Parâmetros**:
  - `name` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `getenv` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcGetenv` no domínio `LowLevelSysLibcContract`.

##### `op libcExit`
```flux
op libcExit = "exit" (as int32: status) as void
```
- **Parâmetros**:
  - `status` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `void`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `exit` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `libcExit` no domínio `LowLevelSysLibcContract`.

### 4.15 Contrato `LowLevelSysPosixContract` [`extern "C" from "libc"`] (`LowLevelSysPosix.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `posixGetpid` | `op posixGetpid = "getpid" () as int32` | `int32` |
| `posixGetppid` | `op posixGetppid = "getppid" () as int32` | `int32` |
| `posixUsleep` | `op posixUsleep = "usleep" (as uint32: usec) as int32` | `int32` |
| `posixSleep` | `op posixSleep = "sleep" (as uint32: sec) as uint32` | `uint32` |
| `posixMmap` | `op posixMmap = "mmap" (as rawptr: addr, as int64: len, as int32: prot, as int32: flags, as int32: fd, as int64: offset) as rawptr` | `rawptr` |
| `posixMunmap` | `op posixMunmap = "munmap" (as rawptr: addr, as int64: len) as int32` | `int32` |
| `posixOpen` | `op posixOpen = "open" (as string: path, as int32: oflag) as int32` | `int32` |
| `posixClose` | `op posixClose = "close" (as int32: fd) as int32` | `int32` |
| `posixRead` | `op posixRead = "read" (as int32: fd, as rawptr: buf, as int64: count) as int64` | `int64` |
| `posixWrite` | `op posixWrite = "write" (as int32: fd, as rawptr: buf, as int64: count) as int64` | `int64` |
| `posixClockGettime` | `op posixClockGettime = "clock_gettime" (as int32: clk_id, as rawptr: tp_ptr) as int32` | `int32` |
| `posixGetenv` | `op posixGetenv = "getenv" (as string: name) as rawptr` | `rawptr` |
| `posixSocket` | `op posixSocket = "socket" (as int32: domain, as int32: stype, as int32: proto) as int32` | `int32` |
| `posixConnect` | `op posixConnect = "connect" (as int32: fd, as rawptr: addr, as uint32: addrlen) as int32` | `int32` |
| `posixBind` | `op posixBind = "bind" (as int32: fd, as rawptr: addr, as uint32: addrlen) as int32` | `int32` |
| `posixListen` | `op posixListen = "listen" (as int32: fd, as int32: backlog) as int32` | `int32` |
| `posixAccept` | `op posixAccept = "accept" (as int32: fd, as rawptr: addr, as rawptr: addrlen) as int32` | `int32` |
| `posixSend` | `op posixSend = "send" (as int32: fd, as rawptr: buf, as int64: len, as int32: flags) as int64` | `int64` |
| `posixRecv` | `op posixRecv = "recv" (as int32: fd, as rawptr: buf, as int64: len, as int32: flags) as int64` | `int64` |
| `posixGetSockName` | `op posixGetSockName = "getsockname" (as int32: fd, as rawptr: addr, as rawptr: addrlen) as int32` | `int32` |
| `posixSetSockOpt` | `op posixSetSockOpt = "setsockopt" (as int32: fd, as int32: level, as int32: optname, as rawptr: optval, as uint32: optlen) as int32` | `int32` |
| `posixGetAddrInfo` | `op posixGetAddrInfo = "getaddrinfo" (as string: node, as string: service, as rawptr: hints, as rawptr: res_ptr) as int32` | `int32` |
| `posixFreeAddrInfo` | `op posixFreeAddrInfo = "freeaddrinfo" (as rawptr: res) as void` | `void` |
| `posixGetNameInfo` | `op posixGetNameInfo = "getnameinfo" (as rawptr: sa, as uint32: salen, as rawptr: host, as uint32: hostlen, as rawptr: serv, as uint32: servlen, as int32: flags) as int32` | `int32` |
| `posixHtons` | `op posixHtons = "htons" (as uint32: hostshort) as uint32` | `uint32` |

#### Ficha Técnica das Operações:

##### `op posixGetpid`
```flux
op posixGetpid = "getpid" () as int32
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `getpid` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixGetpid` no domínio `LowLevelSysPosixContract`.

##### `op posixGetppid`
```flux
op posixGetppid = "getppid" () as int32
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `getppid` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixGetppid` no domínio `LowLevelSysPosixContract`.

##### `op posixUsleep`
```flux
op posixUsleep = "usleep" (as uint32: usec) as int32
```
- **Parâmetros**:
  - `usec` (`uint32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `usleep` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixUsleep` no domínio `LowLevelSysPosixContract`.

##### `op posixSleep`
```flux
op posixSleep = "sleep" (as uint32: sec) as uint32
```
- **Parâmetros**:
  - `sec` (`uint32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `uint32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `sleep` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixSleep` no domínio `LowLevelSysPosixContract`.

##### `op posixMmap`
```flux
op posixMmap = "mmap" (as rawptr: addr, as int64: len, as int32: prot, as int32: flags, as int32: fd, as int64: offset) as rawptr
```
- **Parâmetros**:
  - `addr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `len` (`int64`): Parâmetro de entrada para processamento da operação.
  - `prot` (`int32`): Parâmetro de entrada para processamento da operação.
  - `flags` (`int32`): Parâmetro de entrada para processamento da operação.
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `offset` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `mmap` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixMmap` no domínio `LowLevelSysPosixContract`.

##### `op posixMunmap`
```flux
op posixMunmap = "munmap" (as rawptr: addr, as int64: len) as int32
```
- **Parâmetros**:
  - `addr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `len` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `munmap` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixMunmap` no domínio `LowLevelSysPosixContract`.

##### `op posixOpen`
```flux
op posixOpen = "open" (as string: path, as int32: oflag) as int32
```
- **Parâmetros**:
  - `path` (`string`): Parâmetro de entrada para processamento da operação.
  - `oflag` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `open` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixOpen` no domínio `LowLevelSysPosixContract`.

##### `op posixClose`
```flux
op posixClose = "close" (as int32: fd) as int32
```
- **Parâmetros**:
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `close` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixClose` no domínio `LowLevelSysPosixContract`.

##### `op posixRead`
```flux
op posixRead = "read" (as int32: fd, as rawptr: buf, as int64: count) as int64
```
- **Parâmetros**:
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `buf` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `read` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixRead` no domínio `LowLevelSysPosixContract`.

##### `op posixWrite`
```flux
op posixWrite = "write" (as int32: fd, as rawptr: buf, as int64: count) as int64
```
- **Parâmetros**:
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `buf` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `count` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `write` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixWrite` no domínio `LowLevelSysPosixContract`.

##### `op posixClockGettime`
```flux
op posixClockGettime = "clock_gettime" (as int32: clk_id, as rawptr: tp_ptr) as int32
```
- **Parâmetros**:
  - `clk_id` (`int32`): Parâmetro de entrada para processamento da operação.
  - `tp_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `clock_gettime` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixClockGettime` no domínio `LowLevelSysPosixContract`.

##### `op posixGetenv`
```flux
op posixGetenv = "getenv" (as string: name) as rawptr
```
- **Parâmetros**:
  - `name` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `getenv` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixGetenv` no domínio `LowLevelSysPosixContract`.

##### `op posixSocket`
```flux
op posixSocket = "socket" (as int32: domain, as int32: stype, as int32: proto) as int32
```
- **Parâmetros**:
  - `domain` (`int32`): Parâmetro de entrada para processamento da operação.
  - `stype` (`int32`): Parâmetro de entrada para processamento da operação.
  - `proto` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `socket` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixSocket` no domínio `LowLevelSysPosixContract`.

##### `op posixConnect`
```flux
op posixConnect = "connect" (as int32: fd, as rawptr: addr, as uint32: addrlen) as int32
```
- **Parâmetros**:
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `addr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `addrlen` (`uint32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `connect` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixConnect` no domínio `LowLevelSysPosixContract`.

##### `op posixBind`
```flux
op posixBind = "bind" (as int32: fd, as rawptr: addr, as uint32: addrlen) as int32
```
- **Parâmetros**:
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `addr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `addrlen` (`uint32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `bind` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixBind` no domínio `LowLevelSysPosixContract`.

##### `op posixListen`
```flux
op posixListen = "listen" (as int32: fd, as int32: backlog) as int32
```
- **Parâmetros**:
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `backlog` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `listen` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixListen` no domínio `LowLevelSysPosixContract`.

##### `op posixAccept`
```flux
op posixAccept = "accept" (as int32: fd, as rawptr: addr, as rawptr: addrlen) as int32
```
- **Parâmetros**:
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `addr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `addrlen` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `accept` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixAccept` no domínio `LowLevelSysPosixContract`.

##### `op posixSend`
```flux
op posixSend = "send" (as int32: fd, as rawptr: buf, as int64: len, as int32: flags) as int64
```
- **Parâmetros**:
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `buf` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `len` (`int64`): Parâmetro de entrada para processamento da operação.
  - `flags` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `send` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixSend` no domínio `LowLevelSysPosixContract`.

##### `op posixRecv`
```flux
op posixRecv = "recv" (as int32: fd, as rawptr: buf, as int64: len, as int32: flags) as int64
```
- **Parâmetros**:
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `buf` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `len` (`int64`): Parâmetro de entrada para processamento da operação.
  - `flags` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `recv` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixRecv` no domínio `LowLevelSysPosixContract`.

##### `op posixGetSockName`
```flux
op posixGetSockName = "getsockname" (as int32: fd, as rawptr: addr, as rawptr: addrlen) as int32
```
- **Parâmetros**:
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `addr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `addrlen` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `getsockname` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixGetSockName` no domínio `LowLevelSysPosixContract`.

##### `op posixSetSockOpt`
```flux
op posixSetSockOpt = "setsockopt" (as int32: fd, as int32: level, as int32: optname, as rawptr: optval, as uint32: optlen) as int32
```
- **Parâmetros**:
  - `fd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `level` (`int32`): Parâmetro de entrada para processamento da operação.
  - `optname` (`int32`): Parâmetro de entrada para processamento da operação.
  - `optval` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `optlen` (`uint32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `setsockopt` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixSetSockOpt` no domínio `LowLevelSysPosixContract`.

##### `op posixGetAddrInfo`
```flux
op posixGetAddrInfo = "getaddrinfo" (as string: node, as string: service, as rawptr: hints, as rawptr: res_ptr) as int32
```
- **Parâmetros**:
  - `node` (`string`): Parâmetro de entrada para processamento da operação.
  - `service` (`string`): Parâmetro de entrada para processamento da operação.
  - `hints` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `res_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `getaddrinfo` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixGetAddrInfo` no domínio `LowLevelSysPosixContract`.

##### `op posixFreeAddrInfo`
```flux
op posixFreeAddrInfo = "freeaddrinfo" (as rawptr: res) as void
```
- **Parâmetros**:
  - `res` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `void`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `freeaddrinfo` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixFreeAddrInfo` no domínio `LowLevelSysPosixContract`.

##### `op posixGetNameInfo`
```flux
op posixGetNameInfo = "getnameinfo" (as rawptr: sa, as uint32: salen, as rawptr: host, as uint32: hostlen, as rawptr: serv, as uint32: servlen, as int32: flags) as int32
```
- **Parâmetros**:
  - `sa` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `salen` (`uint32`): Parâmetro de entrada para processamento da operação.
  - `host` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `hostlen` (`uint32`): Parâmetro de entrada para processamento da operação.
  - `serv` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `servlen` (`uint32`): Parâmetro de entrada para processamento da operação.
  - `flags` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `getnameinfo` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixGetNameInfo` no domínio `LowLevelSysPosixContract`.

##### `op posixHtons`
```flux
op posixHtons = "htons" (as uint32: hostshort) as uint32
```
- **Parâmetros**:
  - `hostshort` (`uint32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `uint32`
  - 🔗 FFI Direta (`extern "C"`): chama símbolo `htons` em `libc`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `posixHtons` no domínio `LowLevelSysPosixContract`.

### 4.16 Contrato `LowLevelSysWin32Contract` [`extern "stdcall" from "kernel32.dll"`] (`LowLevelSysWin32.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `win32GetCurrentProcessId` | `op win32GetCurrentProcessId = "GetCurrentProcessId" () as uint32` | `uint32` |
| `win32GetCurrentThreadId` | `op win32GetCurrentThreadId = "GetCurrentThreadId" () as uint32` | `uint32` |
| `win32GetLastError` | `op win32GetLastError = "GetLastError" () as uint32` | `uint32` |
| `win32SetLastError` | `op win32SetLastError = "SetLastError" (as uint32: err) as void` | `void` |
| `win32GetTickCount64` | `op win32GetTickCount64 = "GetTickCount64" () as uint64` | `uint64` |
| `win32Sleep` | `op win32Sleep = "Sleep" (as uint32: ms) as void` | `void` |
| `win32VirtualAlloc` | `op win32VirtualAlloc = "VirtualAlloc" (as rawptr: addr, as int64: size, as uint32: alloc_type, as uint32: protect) as rawptr` | `rawptr` |
| `win32VirtualFree` | `op win32VirtualFree = "VirtualFree" (as rawptr: addr, as int64: size, as uint32: free_type) as bool` | `bool` |
| `win32GetStdHandle` | `op win32GetStdHandle = "GetStdHandle" (as int32: std_handle) as rawptr` | `rawptr` |
| `win32WriteFile` | `op win32WriteFile = "WriteFile" (as rawptr: hfile, as rawptr: buf, as uint32: n_bytes, as rawptr: written_ptr, as rawptr: overlapped) as bool` | `bool` |
| `win32CloseHandle` | `op win32CloseHandle = "CloseHandle" (as rawptr: hobj) as bool` | `bool` |
| `win32LoadLibraryA` | `op win32LoadLibraryA = "LoadLibraryA" (as string: lib_name) as rawptr` | `rawptr` |
| `win32GetProcAddress` | `op win32GetProcAddress = "GetProcAddress" (as rawptr: hmod, as string: proc_name) as rawptr` | `rawptr` |
| `win32FreeLibrary` | `op win32FreeLibrary = "FreeLibrary" (as rawptr: hmod) as bool` | `bool` |
| `win32QueryPerformanceCounter` | `op win32QueryPerformanceCounter = "QueryPerformanceCounter" (as rawptr: out_counter) as bool` | `bool` |
| `win32QueryPerformanceFrequency` | `op win32QueryPerformanceFrequency = "QueryPerformanceFrequency" (as rawptr: out_freq) as bool` | `bool` |

#### Ficha Técnica das Operações:

##### `op win32GetCurrentProcessId`
```flux
op win32GetCurrentProcessId = "GetCurrentProcessId" () as uint32
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `uint32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `GetCurrentProcessId` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32GetCurrentProcessId` no domínio `LowLevelSysWin32Contract`.

##### `op win32GetCurrentThreadId`
```flux
op win32GetCurrentThreadId = "GetCurrentThreadId" () as uint32
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `uint32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `GetCurrentThreadId` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32GetCurrentThreadId` no domínio `LowLevelSysWin32Contract`.

##### `op win32GetLastError`
```flux
op win32GetLastError = "GetLastError" () as uint32
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `uint32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `GetLastError` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32GetLastError` no domínio `LowLevelSysWin32Contract`.

##### `op win32SetLastError`
```flux
op win32SetLastError = "SetLastError" (as uint32: err) as void
```
- **Parâmetros**:
  - `err` (`uint32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `void`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `SetLastError` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32SetLastError` no domínio `LowLevelSysWin32Contract`.

##### `op win32GetTickCount64`
```flux
op win32GetTickCount64 = "GetTickCount64" () as uint64
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `uint64`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `GetTickCount64` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32GetTickCount64` no domínio `LowLevelSysWin32Contract`.

##### `op win32Sleep`
```flux
op win32Sleep = "Sleep" (as uint32: ms) as void
```
- **Parâmetros**:
  - `ms` (`uint32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `void`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `Sleep` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32Sleep` no domínio `LowLevelSysWin32Contract`.

##### `op win32VirtualAlloc`
```flux
op win32VirtualAlloc = "VirtualAlloc" (as rawptr: addr, as int64: size, as uint32: alloc_type, as uint32: protect) as rawptr
```
- **Parâmetros**:
  - `addr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `size` (`int64`): Parâmetro de entrada para processamento da operação.
  - `alloc_type` (`uint32`): Parâmetro de entrada para processamento da operação.
  - `protect` (`uint32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `VirtualAlloc` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32VirtualAlloc` no domínio `LowLevelSysWin32Contract`.

##### `op win32VirtualFree`
```flux
op win32VirtualFree = "VirtualFree" (as rawptr: addr, as int64: size, as uint32: free_type) as bool
```
- **Parâmetros**:
  - `addr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `size` (`int64`): Parâmetro de entrada para processamento da operação.
  - `free_type` (`uint32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `VirtualFree` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32VirtualFree` no domínio `LowLevelSysWin32Contract`.

##### `op win32GetStdHandle`
```flux
op win32GetStdHandle = "GetStdHandle" (as int32: std_handle) as rawptr
```
- **Parâmetros**:
  - `std_handle` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `GetStdHandle` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32GetStdHandle` no domínio `LowLevelSysWin32Contract`.

##### `op win32WriteFile`
```flux
op win32WriteFile = "WriteFile" (as rawptr: hfile, as rawptr: buf, as uint32: n_bytes, as rawptr: written_ptr, as rawptr: overlapped) as bool
```
- **Parâmetros**:
  - `hfile` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `buf` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `n_bytes` (`uint32`): Parâmetro de entrada para processamento da operação.
  - `written_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `overlapped` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `WriteFile` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32WriteFile` no domínio `LowLevelSysWin32Contract`.

##### `op win32CloseHandle`
```flux
op win32CloseHandle = "CloseHandle" (as rawptr: hobj) as bool
```
- **Parâmetros**:
  - `hobj` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `CloseHandle` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32CloseHandle` no domínio `LowLevelSysWin32Contract`.

##### `op win32LoadLibraryA`
```flux
op win32LoadLibraryA = "LoadLibraryA" (as string: lib_name) as rawptr
```
- **Parâmetros**:
  - `lib_name` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `LoadLibraryA` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32LoadLibraryA` no domínio `LowLevelSysWin32Contract`.

##### `op win32GetProcAddress`
```flux
op win32GetProcAddress = "GetProcAddress" (as rawptr: hmod, as string: proc_name) as rawptr
```
- **Parâmetros**:
  - `hmod` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `proc_name` (`string`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `GetProcAddress` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32GetProcAddress` no domínio `LowLevelSysWin32Contract`.

##### `op win32FreeLibrary`
```flux
op win32FreeLibrary = "FreeLibrary" (as rawptr: hmod) as bool
```
- **Parâmetros**:
  - `hmod` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `FreeLibrary` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32FreeLibrary` no domínio `LowLevelSysWin32Contract`.

##### `op win32QueryPerformanceCounter`
```flux
op win32QueryPerformanceCounter = "QueryPerformanceCounter" (as rawptr: out_counter) as bool
```
- **Parâmetros**:
  - `out_counter` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `QueryPerformanceCounter` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32QueryPerformanceCounter` no domínio `LowLevelSysWin32Contract`.

##### `op win32QueryPerformanceFrequency`
```flux
op win32QueryPerformanceFrequency = "QueryPerformanceFrequency" (as rawptr: out_freq) as bool
```
- **Parâmetros**:
  - `out_freq` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `bool`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `QueryPerformanceFrequency` em `kernel32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32QueryPerformanceFrequency` no domínio `LowLevelSysWin32Contract`.

### 4.17 Contrato `LowLevelSysWinSockContract` [`extern "stdcall" from "ws2_32.dll"`] (`LowLevelSysWin32.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `win32WsaStartup` | `op win32WsaStartup = "WSAStartup" (as uint32: version, as rawptr: wsa_data) as int32` | `int32` |
| `win32WsaCleanup` | `op win32WsaCleanup = "WSACleanup" () as int32` | `int32` |
| `win32GetAddrInfo` | `op win32GetAddrInfo = "getaddrinfo" (as string: node, as string: service, as rawptr: hints, as rawptr: res_ptr) as int32` | `int32` |
| `win32FreeAddrInfo` | `op win32FreeAddrInfo = "freeaddrinfo" (as rawptr: res) as void` | `void` |
| `win32GetNameInfo` | `op win32GetNameInfo = "getnameinfo" (as rawptr: sa, as int32: salen, as rawptr: host, as uint32: hostlen, as rawptr: serv, as uint32: servlen, as int32: flags) as int32` | `int32` |
| `win32Socket` | `op win32Socket = "socket" (as int32: af, as int32: stype, as int32: proto) as int64` | `int64` |
| `win32Bind` | `op win32Bind = "bind" (as int64: sock, as rawptr: addr, as int32: namelen) as int32` | `int32` |
| `win32Connect` | `op win32Connect = "connect" (as int64: sock, as rawptr: addr, as int32: namelen) as int32` | `int32` |
| `win32Send` | `op win32Send = "send" (as int64: sock, as rawptr: buf, as int32: len, as int32: flags) as int32` | `int32` |
| `win32Recv` | `op win32Recv = "recv" (as int64: sock, as rawptr: buf, as int32: len, as int32: flags) as int32` | `int32` |
| `win32CloseSocket` | `op win32CloseSocket = "closesocket" (as int64: sock) as int32` | `int32` |
| `win32GetSockName` | `op win32GetSockName = "getsockname" (as int64: sock, as rawptr: addr, as rawptr: namelen) as int32` | `int32` |
| `win32SetSockOpt` | `op win32SetSockOpt = "setsockopt" (as int64: sock, as int32: level, as int32: optname, as rawptr: optval, as int32: optlen) as int32` | `int32` |
| `win32Select` | `op win32Select = "select" (as int32: nfds, as rawptr: rfds, as rawptr: wfds, as rawptr: efds, as rawptr: timeout) as int32` | `int32` |
| `win32IoctlSocket` | `op win32IoctlSocket = "ioctlsocket" (as int64: sock, as int32: cmd, as rawptr: argp) as int32` | `int32` |
| `win32Htons` | `op win32Htons = "htons" (as uint32: hostshort) as uint32` | `uint32` |

#### Ficha Técnica das Operações:

##### `op win32WsaStartup`
```flux
op win32WsaStartup = "WSAStartup" (as uint32: version, as rawptr: wsa_data) as int32
```
- **Parâmetros**:
  - `version` (`uint32`): Parâmetro de entrada para processamento da operação.
  - `wsa_data` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `WSAStartup` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32WsaStartup` no domínio `LowLevelSysWinSockContract`.

##### `op win32WsaCleanup`
```flux
op win32WsaCleanup = "WSACleanup" () as int32
```
- **Parâmetros**:
  - *Nenhum (operação sem parâmetros).*
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `WSACleanup` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32WsaCleanup` no domínio `LowLevelSysWinSockContract`.

##### `op win32GetAddrInfo`
```flux
op win32GetAddrInfo = "getaddrinfo" (as string: node, as string: service, as rawptr: hints, as rawptr: res_ptr) as int32
```
- **Parâmetros**:
  - `node` (`string`): Parâmetro de entrada para processamento da operação.
  - `service` (`string`): Parâmetro de entrada para processamento da operação.
  - `hints` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `res_ptr` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `getaddrinfo` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32GetAddrInfo` no domínio `LowLevelSysWinSockContract`.

##### `op win32FreeAddrInfo`
```flux
op win32FreeAddrInfo = "freeaddrinfo" (as rawptr: res) as void
```
- **Parâmetros**:
  - `res` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `void`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `freeaddrinfo` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32FreeAddrInfo` no domínio `LowLevelSysWinSockContract`.

##### `op win32GetNameInfo`
```flux
op win32GetNameInfo = "getnameinfo" (as rawptr: sa, as int32: salen, as rawptr: host, as uint32: hostlen, as rawptr: serv, as uint32: servlen, as int32: flags) as int32
```
- **Parâmetros**:
  - `sa` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `salen` (`int32`): Parâmetro de entrada para processamento da operação.
  - `host` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `hostlen` (`uint32`): Parâmetro de entrada para processamento da operação.
  - `serv` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `servlen` (`uint32`): Parâmetro de entrada para processamento da operação.
  - `flags` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `getnameinfo` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32GetNameInfo` no domínio `LowLevelSysWinSockContract`.

##### `op win32Socket`
```flux
op win32Socket = "socket" (as int32: af, as int32: stype, as int32: proto) as int64
```
- **Parâmetros**:
  - `af` (`int32`): Parâmetro de entrada para processamento da operação.
  - `stype` (`int32`): Parâmetro de entrada para processamento da operação.
  - `proto` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `socket` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32Socket` no domínio `LowLevelSysWinSockContract`.

##### `op win32Bind`
```flux
op win32Bind = "bind" (as int64: sock, as rawptr: addr, as int32: namelen) as int32
```
- **Parâmetros**:
  - `sock` (`int64`): Parâmetro de entrada para processamento da operação.
  - `addr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `namelen` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `bind` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32Bind` no domínio `LowLevelSysWinSockContract`.

##### `op win32Connect`
```flux
op win32Connect = "connect" (as int64: sock, as rawptr: addr, as int32: namelen) as int32
```
- **Parâmetros**:
  - `sock` (`int64`): Parâmetro de entrada para processamento da operação.
  - `addr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `namelen` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `connect` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32Connect` no domínio `LowLevelSysWinSockContract`.

##### `op win32Send`
```flux
op win32Send = "send" (as int64: sock, as rawptr: buf, as int32: len, as int32: flags) as int32
```
- **Parâmetros**:
  - `sock` (`int64`): Parâmetro de entrada para processamento da operação.
  - `buf` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `len` (`int32`): Parâmetro de entrada para processamento da operação.
  - `flags` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `send` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32Send` no domínio `LowLevelSysWinSockContract`.

##### `op win32Recv`
```flux
op win32Recv = "recv" (as int64: sock, as rawptr: buf, as int32: len, as int32: flags) as int32
```
- **Parâmetros**:
  - `sock` (`int64`): Parâmetro de entrada para processamento da operação.
  - `buf` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `len` (`int32`): Parâmetro de entrada para processamento da operação.
  - `flags` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `recv` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32Recv` no domínio `LowLevelSysWinSockContract`.

##### `op win32CloseSocket`
```flux
op win32CloseSocket = "closesocket" (as int64: sock) as int32
```
- **Parâmetros**:
  - `sock` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `closesocket` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32CloseSocket` no domínio `LowLevelSysWinSockContract`.

##### `op win32GetSockName`
```flux
op win32GetSockName = "getsockname" (as int64: sock, as rawptr: addr, as rawptr: namelen) as int32
```
- **Parâmetros**:
  - `sock` (`int64`): Parâmetro de entrada para processamento da operação.
  - `addr` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `namelen` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `getsockname` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32GetSockName` no domínio `LowLevelSysWinSockContract`.

##### `op win32SetSockOpt`
```flux
op win32SetSockOpt = "setsockopt" (as int64: sock, as int32: level, as int32: optname, as rawptr: optval, as int32: optlen) as int32
```
- **Parâmetros**:
  - `sock` (`int64`): Parâmetro de entrada para processamento da operação.
  - `level` (`int32`): Parâmetro de entrada para processamento da operação.
  - `optname` (`int32`): Parâmetro de entrada para processamento da operação.
  - `optval` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `optlen` (`int32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `setsockopt` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32SetSockOpt` no domínio `LowLevelSysWinSockContract`.

##### `op win32Select`
```flux
op win32Select = "select" (as int32: nfds, as rawptr: rfds, as rawptr: wfds, as rawptr: efds, as rawptr: timeout) as int32
```
- **Parâmetros**:
  - `nfds` (`int32`): Parâmetro de entrada para processamento da operação.
  - `rfds` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `wfds` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `efds` (`rawptr`): Parâmetro de entrada para processamento da operação.
  - `timeout` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `select` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32Select` no domínio `LowLevelSysWinSockContract`.

##### `op win32IoctlSocket`
```flux
op win32IoctlSocket = "ioctlsocket" (as int64: sock, as int32: cmd, as rawptr: argp) as int32
```
- **Parâmetros**:
  - `sock` (`int64`): Parâmetro de entrada para processamento da operação.
  - `cmd` (`int32`): Parâmetro de entrada para processamento da operação.
  - `argp` (`rawptr`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `ioctlsocket` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32IoctlSocket` no domínio `LowLevelSysWinSockContract`.

##### `op win32Htons`
```flux
op win32Htons = "htons" (as uint32: hostshort) as uint32
```
- **Parâmetros**:
  - `hostshort` (`uint32`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `uint32`
  - 🔗 FFI Direta (`extern "stdcall"`): chama símbolo `htons` em `ws2_32.dll`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `win32Htons` no domínio `LowLevelSysWinSockContract`.

### 4.18 Contrato `LowLevelTlsContract` (`LowLevelTls.fdsl`)

| Operação | Assinatura | Retorno |
|---|---|---|
| `lowTlsBufferPtr` | `op lowTlsBufferPtr (as int64: slot_id, as int64: min_size) as rawptr` | `rawptr` |
| `lowTlsGetI64` | `op lowTlsGetI64 (as int64: slot_id) as int64` | `int64` |
| `lowTlsSetI64` | `op lowTlsSetI64 (as int64: slot_id, as int64: val) as int64` | `int64` |

#### Ficha Técnica das Operações:

##### `op lowTlsBufferPtr`
```flux
op lowTlsBufferPtr (as int64: slot_id, as int64: min_size) as rawptr
```
- **Parâmetros**:
  - `slot_id` (`int64`): Parâmetro de entrada para processamento da operação.
  - `min_size` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `rawptr`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowTlsBufferPtr` no domínio `LowLevelTlsContract`.

##### `op lowTlsGetI64`
```flux
op lowTlsGetI64 (as int64: slot_id) as int64
```
- **Parâmetros**:
  - `slot_id` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowTlsGetI64` no domínio `LowLevelTlsContract`.

##### `op lowTlsSetI64`
```flux
op lowTlsSetI64 (as int64: slot_id, as int64: val) as int64
```
- **Parâmetros**:
  - `slot_id` (`int64`): Parâmetro de entrada para processamento da operação.
  - `val` (`int64`): Parâmetro de entrada para processamento da operação.
- **Retorno e Emissão**:
  - Tipo de dado: `int64`
  - ✅ Emite `nice` com status `"ok"`
- **Descrição Funcional**:
  - Executa a funcionalidade canônica de `lowTlsSetI64` no domínio `LowLevelTlsContract`.

---

## 5. Exemplos Canônicos de Uso em TheFlux

O exemplo a seguir demonstra a importação e o consumo prático da biblioteca:

```flux
# Exemplo Canônico de Consumo da LowLevelStdLib
use LowLevelStdLib

program (ExemploLowLevelStdLib) {
      println("==================================================")
      println("  Demonstracao da Standard Library: LowLevelStdLib")
      println("==================================================")

      # Chamada da operacao canônica
      mut as data: resultado = LowLevelStdLib::lowSwapBytes32(0x12345678)
      println("Resultado obtido: " + resultado)

      println("Demonstracao concluida com sucesso.")
}
```

---

> [!TIP]
> Para consultar a visão arquitetural unificada de todas as bibliotecas, consulte o documento principal [StdLibs.md](../StdLibs.md).
