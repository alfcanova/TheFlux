# 📚 `LowLevelStdLib` — Real RAM Memory, Raw Pointers (`rawptr`), Atomics, CPU Intrinsics & Polyglot FFI

> **Architectural Pillar**: Pillar 4 (System, I/O & Network)  
> **Status**: ✅ Certified on v1.2.0 (`in`, FVM v2 `vm`/`vmr`, `llvm`, `wat`/`was` 1.0/2.0/3.0)  
> **Master File**: `stdlib/LowLevelStdLib/LowLevelStdLib.fdsl`  
> **Import Mode**: `use LowLevelStdLib` or `use LowLevelStdLib::<Module>::<operation>`

---

## 1. Overview and Capabilities

The **`LowLevelStdLib`** standard library is an integral component of the official TheFlux language ecosystem, providing certified system-level algorithms and robust capabilities.

100% real systems programming layer (zero map simulation): unmanaged RAM allocation and typed loads/stores (`LowLevelRawMem`, `LowLevelMemoryAccess`, `LowLevelBlockMemory`, `LowLevelBuffer` via `rawptr`), hardware atomics (`LowLevelAtomics`), thread-local storage (`LowLevelTls`), CPU intrinsics (`CPUID`/`XGETBV`/`RDTSC`), dynamic shared libraries and polyglot probing (`LowLevelPolyglot`), alignment/endianness/bit ops, and direct OS FFI contracts (`LowLevelSysLibc`, `LowLevelSysPosix`, `LowLevelSysWin32`). Raw operations require `unsafe { ... }` (`SEM017`); physical CPU instructions and host FFI are blocked on WebAssembly targets (`SEM018`/`SEM019`).

### 1.1 Key Architectural Principles and Design
- **Static Fusion and Zero-Overhead**: All domain modules are transparently fused into the `LowLevelStdLib` unified agent at compile time, avoiding virtual dispatch penalties.
- **Safety and Isolation**: Operations strictly validate parameter bounds and guarantee predictable error semantics via contract definitions.
- **Multi-Target Compatibility**: Supported across the interpreter (`in`), FVM v2 (`vm`, `vmr` binary `FLXB`), native AOT LLVM (`llvm` backed by Rust `libfluxrt`), and WebAssembly (`wat`/`was` 1.0, 2.0, and 3.0, excluding host ABI / physical CPU ops guarded by `SEM018`/`SEM019`).

---

## 2. Modular Structure and Contracts

The library comprises **17 domain modules** declaring a total of **269 public operations**:

| Domain Source File | Formal Contract | Domain Responsibility | Ops Count |
|---|---|---|:---:|
| `LowLevelAlignment.fdsl` | `LowLevelAlignmentContract` | Specialized domain for `LowLevelAlignment` | 9 |
| `LowLevelAtomics.fdsl` | `LowLevelAtomicsContract` | Specialized domain for `LowLevelAtomics` | 14 |
| `LowLevelBitInspection.fdsl` | `LowLevelBitInspectionContract` | Specialized domain for `LowLevelBitInspection` | 12 |
| `LowLevelBitwise.fdsl` | `LowLevelBitwiseContract` | Specialized domain for `LowLevelBitwise` | 7 |
| `LowLevelBlockMemory.fdsl` | `LowLevelBlockMemoryContract` | Specialized domain for `LowLevelBlockMemory` | 5 |
| `LowLevelBuffer.fdsl` | `LowLevelBufferContract` | Specialized domain for `LowLevelBuffer` | 14 |
| `LowLevelConstants.fdsl` | `LowLevelConstantsContract` | Specialized domain for `LowLevelConstants` | 28 |
| `LowLevelCpuIntrinsic.fdsl` | `LowLevelCpuIntrinsicContract` | Specialized domain for `LowLevelCpuIntrinsic` | 13 |
| `LowLevelEndianness.fdsl` | `LowLevelEndiannessContract` | Specialized domain for `LowLevelEndianness` | 10 |
| `LowLevelMemoryAccess.fdsl` | `LowLevelMemoryAccessContract` | Specialized domain for `LowLevelMemoryAccess` | 18 |
| `LowLevelPolyglot.fdsl` | `LowLevelPolyglotContract` | Specialized domain for `LowLevelPolyglot` | 6 |
| `LowLevelRawMem.fdsl` | `LowLevelRawMemContract` | Specialized domain for `LowLevelRawMem` | 47 |
| `LowLevelShiftRotate.fdsl` | `LowLevelShiftRotateContract` | Specialized domain for `LowLevelShiftRotate` | 9 |
| `LowLevelSysLibc.fdsl` | `LowLevelSysLibcContract` | Specialized domain for `LowLevelSysLibc` | 17 |
| `LowLevelSysPosix.fdsl` | `LowLevelSysPosixContract` | Specialized domain for `LowLevelSysPosix` | 25 |
| `LowLevelSysWin32.fdsl` | `LowLevelSysWin32Contract` | Specialized domain for `LowLevelSysWin32` | 16 |
| `LowLevelSysWin32.fdsl` | `LowLevelSysWinSockContract` | Specialized domain for `LowLevelSysWin32` | 16 |
| `LowLevelTls.fdsl` | `LowLevelTlsContract` | Specialized domain for `LowLevelTls` | 3 |

---

## 3. Public Types, Structures, and Enumerations

The `LowLevelStdLib` library operates directly on primitive native TheFlux types (`string`, `int64`, `float64`, `bool`, `list of data`, etc.) without requiring custom composite types.

---

## 4. Detailed Operations Catalog by Domain

### 4.1 Contract `LowLevelAlignmentContract` (`LowLevelAlignment.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op lowIsAligned`
```flux
op lowIsAligned (as int64: address, as int64: alignment) as bool
```
- **Parameters**:
  - `address` (`int64`): Input argument for operation execution.
  - `alignment` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowIsAligned` functionality within the `LowLevelAlignmentContract` domain.

##### `op lowAlignForward`
```flux
op lowAlignForward (as int64: address, as int64: alignment) as int64
```
- **Parameters**:
  - `address` (`int64`): Input argument for operation execution.
  - `alignment` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAlignForward` functionality within the `LowLevelAlignmentContract` domain.

##### `op lowAlignBackward`
```flux
op lowAlignBackward (as int64: address, as int64: alignment) as int64
```
- **Parameters**:
  - `address` (`int64`): Input argument for operation execution.
  - `alignment` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAlignBackward` functionality within the `LowLevelAlignmentContract` domain.

##### `op lowAlignmentPadding`
```flux
op lowAlignmentPadding (as int64: address, as int64: alignment) as int64
```
- **Parameters**:
  - `address` (`int64`): Input argument for operation execution.
  - `alignment` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAlignmentPadding` functionality within the `LowLevelAlignmentContract` domain.

##### `op lowAddressOffset`
```flux
op lowAddressOffset (as int64: base_address, as int64: offset_bytes) as int64
```
- **Parameters**:
  - `base_address` (`int64`): Input argument for operation execution.
  - `offset_bytes` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAddressOffset` functionality within the `LowLevelAlignmentContract` domain.

##### `op lowAddressDifference`
```flux
op lowAddressDifference (as int64: addr1, as int64: addr2) as int64
```
- **Parameters**:
  - `addr1` (`int64`): Input argument for operation execution.
  - `addr2` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAddressDifference` functionality within the `LowLevelAlignmentContract` domain.

##### `op lowSizeOfStruct`
```flux
op lowSizeOfStruct (as string: struct_name) as int64
```
- **Parameters**:
  - `struct_name` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowSizeOfStruct` functionality within the `LowLevelAlignmentContract` domain.

##### `op lowAlignOfStruct`
```flux
op lowAlignOfStruct (as string: struct_name) as int64
```
- **Parameters**:
  - `struct_name` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAlignOfStruct` functionality within the `LowLevelAlignmentContract` domain.

##### `op lowOffsetOf`
```flux
op lowOffsetOf (as string: struct_name, as string: field_name) as int64
```
- **Parameters**:
  - `struct_name` (`string`): Input argument for operation execution.
  - `field_name` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowOffsetOf` functionality within the `LowLevelAlignmentContract` domain.

### 4.2 Contract `LowLevelAtomicsContract` (`LowLevelAtomics.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op lowAtomicLoadI32`
```flux
op lowAtomicLoadI32 (as rawptr: p) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicLoadI32` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicLoadI64`
```flux
op lowAtomicLoadI64 (as rawptr: p) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicLoadI64` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicStoreI32`
```flux
op lowAtomicStoreI32 (as rawptr: p, as int64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicStoreI32` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicStoreI64`
```flux
op lowAtomicStoreI64 (as rawptr: p, as int64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicStoreI64` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicFetchAddI32`
```flux
op lowAtomicFetchAddI32 (as rawptr: p, as int64: delta) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `delta` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicFetchAddI32` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicFetchAddI64`
```flux
op lowAtomicFetchAddI64 (as rawptr: p, as int64: delta) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `delta` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicFetchAddI64` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicFetchSubI32`
```flux
op lowAtomicFetchSubI32 (as rawptr: p, as int64: delta) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `delta` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicFetchSubI32` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicFetchSubI64`
```flux
op lowAtomicFetchSubI64 (as rawptr: p, as int64: delta) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `delta` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicFetchSubI64` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicCasI32`
```flux
op lowAtomicCasI32 (as rawptr: p, as int64: expected, as int64: desired) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `expected` (`int64`): Input argument for operation execution.
  - `desired` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicCasI32` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicCasI64`
```flux
op lowAtomicCasI64 (as rawptr: p, as int64: expected, as int64: desired) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `expected` (`int64`): Input argument for operation execution.
  - `desired` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicCasI64` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicXchgI32`
```flux
op lowAtomicXchgI32 (as rawptr: p, as int64: desired) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `desired` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicXchgI32` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicXchgI64`
```flux
op lowAtomicXchgI64 (as rawptr: p, as int64: desired) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `desired` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicXchgI64` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicFenceSeqCst`
```flux
op lowAtomicFenceSeqCst () as bool
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicFenceSeqCst` functionality within the `LowLevelAtomicsContract` domain.

##### `op lowAtomicFenceAcqRel`
```flux
op lowAtomicFenceAcqRel () as bool
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowAtomicFenceAcqRel` functionality within the `LowLevelAtomicsContract` domain.

### 4.3 Contract `LowLevelBitInspectionContract` (`LowLevelBitInspection.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op lowBitCheck`
```flux
op lowBitCheck (as int64: value, as int64: bit_index) as bool
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bit_index` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitCheck` functionality within the `LowLevelBitInspectionContract` domain.

##### `op lowBitSet`
```flux
op lowBitSet (as int64: value, as int64: bit_index) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bit_index` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitSet` functionality within the `LowLevelBitInspectionContract` domain.

##### `op lowBitClear`
```flux
op lowBitClear (as int64: value, as int64: bit_index) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bit_index` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitClear` functionality within the `LowLevelBitInspectionContract` domain.

##### `op lowBitToggle`
```flux
op lowBitToggle (as int64: value, as int64: bit_index) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bit_index` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitToggle` functionality within the `LowLevelBitInspectionContract` domain.

##### `op lowBitWrite`
```flux
op lowBitWrite (as int64: value, as int64: bit_index, as bool: state) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bit_index` (`int64`): Input argument for operation execution.
  - `state` (`bool`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitWrite` functionality within the `LowLevelBitInspectionContract` domain.

##### `op lowPopCount`
```flux
op lowPopCount (as int64: value) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowPopCount` functionality within the `LowLevelBitInspectionContract` domain.

##### `op lowCountLeadingZeros`
```flux
op lowCountLeadingZeros (as int64: value, as int64: width) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `width` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCountLeadingZeros` functionality within the `LowLevelBitInspectionContract` domain.

##### `op lowCountTrailingZeros`
```flux
op lowCountTrailingZeros (as int64: value) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCountTrailingZeros` functionality within the `LowLevelBitInspectionContract` domain.

##### `op lowParity`
```flux
op lowParity (as int64: value) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowParity` functionality within the `LowLevelBitInspectionContract` domain.

##### `op lowReverseBits`
```flux
op lowReverseBits (as int64: value, as int64: width) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `width` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowReverseBits` functionality within the `LowLevelBitInspectionContract` domain.

##### `op lowBitExtract`
```flux
op lowBitExtract (as int64: value, as int64: start_bit, as int64: num_bits) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `start_bit` (`int64`): Input argument for operation execution.
  - `num_bits` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitExtract` functionality within the `LowLevelBitInspectionContract` domain.

##### `op lowBitInsert`
```flux
op lowBitInsert (as int64: target, as int64: source, as int64: start_bit, as int64: num_bits) as int64
```
- **Parameters**:
  - `target` (`int64`): Input argument for operation execution.
  - `source` (`int64`): Input argument for operation execution.
  - `start_bit` (`int64`): Input argument for operation execution.
  - `num_bits` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitInsert` functionality within the `LowLevelBitInspectionContract` domain.

### 4.4 Contract `LowLevelBitwiseContract` (`LowLevelBitwise.fdsl`)

| Operation | Formal Signature | Return Type |
|---|---|---|
| `lowBitAnd` | `op lowBitAnd (as int64: a, as int64: b) as int64` | `int64` |
| `lowBitOr` | `op lowBitOr (as int64: a, as int64: b) as int64` | `int64` |
| `lowBitXor` | `op lowBitXor (as int64: a, as int64: b) as int64` | `int64` |
| `lowBitNot` | `op lowBitNot (as int64: a) as int64` | `int64` |
| `lowBitNand` | `op lowBitNand (as int64: a, as int64: b) as int64` | `int64` |
| `lowBitNor` | `op lowBitNor (as int64: a, as int64: b) as int64` | `int64` |
| `lowBitXnor` | `op lowBitXnor (as int64: a, as int64: b) as int64` | `int64` |

#### Operation Technical Specifications:

##### `op lowBitAnd`
```flux
op lowBitAnd (as int64: a, as int64: b) as int64
```
- **Parameters**:
  - `a` (`int64`): Input argument for operation execution.
  - `b` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitAnd` functionality within the `LowLevelBitwiseContract` domain.

##### `op lowBitOr`
```flux
op lowBitOr (as int64: a, as int64: b) as int64
```
- **Parameters**:
  - `a` (`int64`): Input argument for operation execution.
  - `b` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitOr` functionality within the `LowLevelBitwiseContract` domain.

##### `op lowBitXor`
```flux
op lowBitXor (as int64: a, as int64: b) as int64
```
- **Parameters**:
  - `a` (`int64`): Input argument for operation execution.
  - `b` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitXor` functionality within the `LowLevelBitwiseContract` domain.

##### `op lowBitNot`
```flux
op lowBitNot (as int64: a) as int64
```
- **Parameters**:
  - `a` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitNot` functionality within the `LowLevelBitwiseContract` domain.

##### `op lowBitNand`
```flux
op lowBitNand (as int64: a, as int64: b) as int64
```
- **Parameters**:
  - `a` (`int64`): Input argument for operation execution.
  - `b` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitNand` functionality within the `LowLevelBitwiseContract` domain.

##### `op lowBitNor`
```flux
op lowBitNor (as int64: a, as int64: b) as int64
```
- **Parameters**:
  - `a` (`int64`): Input argument for operation execution.
  - `b` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitNor` functionality within the `LowLevelBitwiseContract` domain.

##### `op lowBitXnor`
```flux
op lowBitXnor (as int64: a, as int64: b) as int64
```
- **Parameters**:
  - `a` (`int64`): Input argument for operation execution.
  - `b` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBitXnor` functionality within the `LowLevelBitwiseContract` domain.

### 4.5 Contract `LowLevelBlockMemoryContract` (`LowLevelBlockMemory.fdsl`)

| Operation | Formal Signature | Return Type |
|---|---|---|
| `lowMemoryCopy` | `op lowMemoryCopy (as int64: mem, as int64: src_addr, as int64: dst_addr, as int64: count) as int64` | `int64` |
| `lowMemorySet` | `op lowMemorySet (as int64: mem, as int64: dst_addr, as int64: byte_val, as int64: count) as int64` | `int64` |
| `lowMemoryCompare` | `op lowMemoryCompare (as int64: mem, as int64: addr1, as int64: addr2, as int64: count) as int64` | `int64` |
| `lowMemoryClear` | `op lowMemoryClear (as int64: mem, as int64: address, as int64: count) as int64` | `int64` |
| `lowMemoryDump` | `op lowMemoryDump (as int64: mem, as int64: address, as int64: count) as string` | `string` |

#### Operation Technical Specifications:

##### `op lowMemoryCopy`
```flux
op lowMemoryCopy (as int64: mem, as int64: src_addr, as int64: dst_addr, as int64: count) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `src_addr` (`int64`): Input argument for operation execution.
  - `dst_addr` (`int64`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryCopy` functionality within the `LowLevelBlockMemoryContract` domain.

##### `op lowMemorySet`
```flux
op lowMemorySet (as int64: mem, as int64: dst_addr, as int64: byte_val, as int64: count) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `dst_addr` (`int64`): Input argument for operation execution.
  - `byte_val` (`int64`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemorySet` functionality within the `LowLevelBlockMemoryContract` domain.

##### `op lowMemoryCompare`
```flux
op lowMemoryCompare (as int64: mem, as int64: addr1, as int64: addr2, as int64: count) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `addr1` (`int64`): Input argument for operation execution.
  - `addr2` (`int64`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryCompare` functionality within the `LowLevelBlockMemoryContract` domain.

##### `op lowMemoryClear`
```flux
op lowMemoryClear (as int64: mem, as int64: address, as int64: count) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `address` (`int64`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryClear` functionality within the `LowLevelBlockMemoryContract` domain.

##### `op lowMemoryDump`
```flux
op lowMemoryDump (as int64: mem, as int64: address, as int64: count) as string
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `address` (`int64`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `string`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryDump` functionality within the `LowLevelBlockMemoryContract` domain.

### 4.6 Contract `LowLevelBufferContract` (`LowLevelBuffer.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op lowBufferNew`
```flux
op lowBufferNew (as int64: capacity) as int64
```
- **Parameters**:
  - `capacity` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferNew` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferFree`
```flux
op lowBufferFree (as int64: buf) as bool
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferFree` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferLength`
```flux
op lowBufferLength (as int64: buf) as int64
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferLength` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferCapacity`
```flux
op lowBufferCapacity (as int64: buf) as int64
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferCapacity` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferWriteByte`
```flux
op lowBufferWriteByte (as int64: buf, as int64: val) as int64
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferWriteByte` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferWriteHWord`
```flux
op lowBufferWriteHWord (as int64: buf, as int64: val) as int64
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferWriteHWord` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferWriteWord`
```flux
op lowBufferWriteWord (as int64: buf, as int64: val) as int64
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferWriteWord` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferWriteDWord`
```flux
op lowBufferWriteDWord (as int64: buf, as int64: val) as int64
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferWriteDWord` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferReadByte`
```flux
op lowBufferReadByte (as int64: buf, as int64: offset) as int64
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
  - `offset` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferReadByte` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferReadHWord`
```flux
op lowBufferReadHWord (as int64: buf, as int64: offset) as int64
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
  - `offset` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferReadHWord` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferReadWord`
```flux
op lowBufferReadWord (as int64: buf, as int64: offset) as int64
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
  - `offset` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferReadWord` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferReadDWord`
```flux
op lowBufferReadDWord (as int64: buf, as int64: offset) as int64
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
  - `offset` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferReadDWord` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferToHex`
```flux
op lowBufferToHex (as int64: buf) as string
```
- **Parameters**:
  - `buf` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `string`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferToHex` functionality within the `LowLevelBufferContract` domain.

##### `op lowBufferFromHex`
```flux
op lowBufferFromHex (as string: hex_str) as int64
```
- **Parameters**:
  - `hex_str` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowBufferFromHex` functionality within the `LowLevelBufferContract` domain.

### 4.7 Contract `LowLevelConstantsContract` (`LowLevelConstants.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op mask8`
```flux
op mask8 () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `mask8` functionality within the `LowLevelConstantsContract` domain.

##### `op mask16`
```flux
op mask16 () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `mask16` functionality within the `LowLevelConstantsContract` domain.

##### `op mask32`
```flux
op mask32 () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `mask32` functionality within the `LowLevelConstantsContract` domain.

##### `op mask64`
```flux
op mask64 () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `mask64` functionality within the `LowLevelConstantsContract` domain.

##### `op int8Min`
```flux
op int8Min () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `int8Min` functionality within the `LowLevelConstantsContract` domain.

##### `op int8Max`
```flux
op int8Max () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `int8Max` functionality within the `LowLevelConstantsContract` domain.

##### `op uint8Max`
```flux
op uint8Max () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `uint8Max` functionality within the `LowLevelConstantsContract` domain.

##### `op int16Min`
```flux
op int16Min () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `int16Min` functionality within the `LowLevelConstantsContract` domain.

##### `op int16Max`
```flux
op int16Max () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `int16Max` functionality within the `LowLevelConstantsContract` domain.

##### `op uint16Max`
```flux
op uint16Max () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `uint16Max` functionality within the `LowLevelConstantsContract` domain.

##### `op int32Min`
```flux
op int32Min () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `int32Min` functionality within the `LowLevelConstantsContract` domain.

##### `op int32Max`
```flux
op int32Max () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `int32Max` functionality within the `LowLevelConstantsContract` domain.

##### `op uint32Max`
```flux
op uint32Max () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `uint32Max` functionality within the `LowLevelConstantsContract` domain.

##### `op int64Min`
```flux
op int64Min () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `int64Min` functionality within the `LowLevelConstantsContract` domain.

##### `op int64Max`
```flux
op int64Max () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `int64Max` functionality within the `LowLevelConstantsContract` domain.

##### `op sizeByte`
```flux
op sizeByte () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `sizeByte` functionality within the `LowLevelConstantsContract` domain.

##### `op sizeHWord`
```flux
op sizeHWord () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `sizeHWord` functionality within the `LowLevelConstantsContract` domain.

##### `op sizeWord`
```flux
op sizeWord () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `sizeWord` functionality within the `LowLevelConstantsContract` domain.

##### `op sizeDWord`
```flux
op sizeDWord () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `sizeDWord` functionality within the `LowLevelConstantsContract` domain.

##### `op bitsByte`
```flux
op bitsByte () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `bitsByte` functionality within the `LowLevelConstantsContract` domain.

##### `op bitsHWord`
```flux
op bitsHWord () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `bitsHWord` functionality within the `LowLevelConstantsContract` domain.

##### `op bitsWord`
```flux
op bitsWord () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `bitsWord` functionality within the `LowLevelConstantsContract` domain.

##### `op bitsDWord`
```flux
op bitsDWord () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `bitsDWord` functionality within the `LowLevelConstantsContract` domain.

##### `op pageSize4K`
```flux
op pageSize4K () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `pageSize4K` functionality within the `LowLevelConstantsContract` domain.

##### `op pageSizeHuge2M`
```flux
op pageSizeHuge2M () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `pageSizeHuge2M` functionality within the `LowLevelConstantsContract` domain.

##### `op cacheLineSize`
```flux
op cacheLineSize () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `cacheLineSize` functionality within the `LowLevelConstantsContract` domain.

##### `op endianLittle`
```flux
op endianLittle () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `endianLittle` functionality within the `LowLevelConstantsContract` domain.

##### `op endianBig`
```flux
op endianBig () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `endianBig` functionality within the `LowLevelConstantsContract` domain.

### 4.8 Contract `LowLevelCpuIntrinsicContract` (`LowLevelCpuIntrinsic.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op lowCpuCpuid`
```flux
op lowCpuCpuid (as int64: leaf, as int64: subleaf, as rawptr: out_regs_ptr) as bool
```
- **Parameters**:
  - `leaf` (`int64`): Input argument for operation execution.
  - `subleaf` (`int64`): Input argument for operation execution.
  - `out_regs_ptr` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuCpuid` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuCpuidReg`
```flux
op lowCpuCpuidReg (as int64: leaf, as int64: subleaf, as int64: reg_idx) as int64
```
- **Parameters**:
  - `leaf` (`int64`): Input argument for operation execution.
  - `subleaf` (`int64`): Input argument for operation execution.
  - `reg_idx` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuCpuidReg` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuXgetbv`
```flux
op lowCpuXgetbv (as int64: xcr) as int64
```
- **Parameters**:
  - `xcr` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuXgetbv` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuRdtsc`
```flux
op lowCpuRdtsc () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuRdtsc` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuPause`
```flux
op lowCpuPause () as bool
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuPause` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuArm64Midr`
```flux
op lowCpuArm64Midr () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuArm64Midr` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuArm64Cntfrq`
```flux
op lowCpuArm64Cntfrq () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuArm64Cntfrq` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuRiscvRdtime`
```flux
op lowCpuRiscvRdtime () as int64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuRiscvRdtime` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuAuxval`
```flux
op lowCpuAuxval (as int64: kind) as int64
```
- **Parameters**:
  - `kind` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuAuxval` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuFmaF64`
```flux
op lowCpuFmaF64 (as float64: a, as float64: b, as float64: c) as float64
```
- **Parameters**:
  - `a` (`float64`): Input argument for operation execution.
  - `b` (`float64`): Input argument for operation execution.
  - `c` (`float64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `float64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuFmaF64` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuSqrtF64`
```flux
op lowCpuSqrtF64 (as float64: x) as float64
```
- **Parameters**:
  - `x` (`float64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `float64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuSqrtF64` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuTargetOs`
```flux
op lowCpuTargetOs () as string
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `string`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuTargetOs` functionality within the `LowLevelCpuIntrinsicContract` domain.

##### `op lowCpuTargetArch`
```flux
op lowCpuTargetArch () as string
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `string`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowCpuTargetArch` functionality within the `LowLevelCpuIntrinsicContract` domain.

### 4.9 Contract `LowLevelEndiannessContract` (`LowLevelEndianness.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op lowIsLittleEndian`
```flux
op lowIsLittleEndian () as bool
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowIsLittleEndian` functionality within the `LowLevelEndiannessContract` domain.

##### `op lowByteSwap16`
```flux
op lowByteSwap16 (as int64: v) as int64
```
- **Parameters**:
  - `v` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowByteSwap16` functionality within the `LowLevelEndiannessContract` domain.

##### `op lowByteSwap32`
```flux
op lowByteSwap32 (as int64: v) as int64
```
- **Parameters**:
  - `v` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowByteSwap32` functionality within the `LowLevelEndiannessContract` domain.

##### `op lowByteSwap64`
```flux
op lowByteSwap64 (as int64: v) as int64
```
- **Parameters**:
  - `v` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowByteSwap64` functionality within the `LowLevelEndiannessContract` domain.

##### `op lowHostToNetwork16`
```flux
op lowHostToNetwork16 (as int64: v) as int64
```
- **Parameters**:
  - `v` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowHostToNetwork16` functionality within the `LowLevelEndiannessContract` domain.

##### `op lowNetworkToHost16`
```flux
op lowNetworkToHost16 (as int64: v) as int64
```
- **Parameters**:
  - `v` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowNetworkToHost16` functionality within the `LowLevelEndiannessContract` domain.

##### `op lowHostToNetwork32`
```flux
op lowHostToNetwork32 (as int64: v) as int64
```
- **Parameters**:
  - `v` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowHostToNetwork32` functionality within the `LowLevelEndiannessContract` domain.

##### `op lowNetworkToHost32`
```flux
op lowNetworkToHost32 (as int64: v) as int64
```
- **Parameters**:
  - `v` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowNetworkToHost32` functionality within the `LowLevelEndiannessContract` domain.

##### `op lowHostToNetwork64`
```flux
op lowHostToNetwork64 (as int64: v) as int64
```
- **Parameters**:
  - `v` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowHostToNetwork64` functionality within the `LowLevelEndiannessContract` domain.

##### `op lowNetworkToHost64`
```flux
op lowNetworkToHost64 (as int64: v) as int64
```
- **Parameters**:
  - `v` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowNetworkToHost64` functionality within the `LowLevelEndiannessContract` domain.

### 4.10 Contract `LowLevelMemoryAccessContract` (`LowLevelMemoryAccess.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op lowMemoryInit`
```flux
op lowMemoryInit (as int64: size_bytes) as int64
```
- **Parameters**:
  - `size_bytes` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryInit` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMemoryFree`
```flux
op lowMemoryFree (as int64: mem) as bool
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryFree` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMemoryPtr`
```flux
op lowMemoryPtr (as int64: mem) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryPtr` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMemoryPeekByte`
```flux
op lowMemoryPeekByte (as int64: mem, as int64: address) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `address` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryPeekByte` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMemoryPokeByte`
```flux
op lowMemoryPokeByte (as int64: mem, as int64: address, as int64: value) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `address` (`int64`): Input argument for operation execution.
  - `value` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryPokeByte` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMemoryPeekHWord`
```flux
op lowMemoryPeekHWord (as int64: mem, as int64: address) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `address` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryPeekHWord` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMemoryPokeHWord`
```flux
op lowMemoryPokeHWord (as int64: mem, as int64: address, as int64: value) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `address` (`int64`): Input argument for operation execution.
  - `value` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryPokeHWord` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMemoryPeekWord`
```flux
op lowMemoryPeekWord (as int64: mem, as int64: address) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `address` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryPeekWord` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMemoryPokeWord`
```flux
op lowMemoryPokeWord (as int64: mem, as int64: address, as int64: value) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `address` (`int64`): Input argument for operation execution.
  - `value` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryPokeWord` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMemoryPeekDWord`
```flux
op lowMemoryPeekDWord (as int64: mem, as int64: address) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `address` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryPeekDWord` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMemoryPokeDWord`
```flux
op lowMemoryPokeDWord (as int64: mem, as int64: address, as int64: value) as int64
```
- **Parameters**:
  - `mem` (`int64`): Input argument for operation execution.
  - `address` (`int64`): Input argument for operation execution.
  - `value` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMemoryPokeDWord` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowByteGet`
```flux
op lowByteGet (as int64: value, as int64: byte_index) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `byte_index` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowByteGet` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowByteSet`
```flux
op lowByteSet (as int64: value, as int64: byte_index, as int64: byte_val) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `byte_index` (`int64`): Input argument for operation execution.
  - `byte_val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowByteSet` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowHWordGet`
```flux
op lowHWordGet (as int64: value, as int64: hword_index) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `hword_index` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowHWordGet` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowWordGet`
```flux
op lowWordGet (as int64: value, as int64: word_index) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `word_index` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowWordGet` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMakeHWord`
```flux
op lowMakeHWord (as int64: b0, as int64: b1) as int64
```
- **Parameters**:
  - `b0` (`int64`): Input argument for operation execution.
  - `b1` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMakeHWord` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMakeWord`
```flux
op lowMakeWord (as int64: b0, as int64: b1, as int64: b2, as int64: b3) as int64
```
- **Parameters**:
  - `b0` (`int64`): Input argument for operation execution.
  - `b1` (`int64`): Input argument for operation execution.
  - `b2` (`int64`): Input argument for operation execution.
  - `b3` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMakeWord` functionality within the `LowLevelMemoryAccessContract` domain.

##### `op lowMakeDWord`
```flux
op lowMakeDWord (as int64: w0, as int64: w1) as int64
```
- **Parameters**:
  - `w0` (`int64`): Input argument for operation execution.
  - `w1` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowMakeDWord` functionality within the `LowLevelMemoryAccessContract` domain.

### 4.11 Contract `LowLevelPolyglotContract` (`LowLevelPolyglot.fdsl`)

| Operation | Formal Signature | Return Type |
|---|---|---|
| `lowPolySupportedLanguages` | `op lowPolySupportedLanguages () as list of string` | `list of string` |
| `lowPolyHasToolchain` | `op lowPolyHasToolchain (as string: lang) as bool` | `bool` |
| `lowPolyOpenSharedLib` | `op lowPolyOpenSharedLib (as string: path) as int64` | `int64` |
| `lowPolyResolveSymbol` | `op lowPolyResolveSymbol (as int64: lib_handle, as string: sym_name) as rawptr` | `rawptr` |
| `lowPolyCloseSharedLib` | `op lowPolyCloseSharedLib (as int64: lib_handle) as bool` | `bool` |
| `lowPolyLastError` | `op lowPolyLastError () as string` | `string` |

#### Operation Technical Specifications:

##### `op lowPolySupportedLanguages`
```flux
op lowPolySupportedLanguages () as list of string
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `list of string`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowPolySupportedLanguages` functionality within the `LowLevelPolyglotContract` domain.

##### `op lowPolyHasToolchain`
```flux
op lowPolyHasToolchain (as string: lang) as bool
```
- **Parameters**:
  - `lang` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowPolyHasToolchain` functionality within the `LowLevelPolyglotContract` domain.

##### `op lowPolyOpenSharedLib`
```flux
op lowPolyOpenSharedLib (as string: path) as int64
```
- **Parameters**:
  - `path` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowPolyOpenSharedLib` functionality within the `LowLevelPolyglotContract` domain.

##### `op lowPolyResolveSymbol`
```flux
op lowPolyResolveSymbol (as int64: lib_handle, as string: sym_name) as rawptr
```
- **Parameters**:
  - `lib_handle` (`int64`): Input argument for operation execution.
  - `sym_name` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowPolyResolveSymbol` functionality within the `LowLevelPolyglotContract` domain.

##### `op lowPolyCloseSharedLib`
```flux
op lowPolyCloseSharedLib (as int64: lib_handle) as bool
```
- **Parameters**:
  - `lib_handle` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowPolyCloseSharedLib` functionality within the `LowLevelPolyglotContract` domain.

##### `op lowPolyLastError`
```flux
op lowPolyLastError () as string
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `string`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowPolyLastError` functionality within the `LowLevelPolyglotContract` domain.

### 4.12 Contract `LowLevelRawMemContract` (`LowLevelRawMem.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op lowRawNull`
```flux
op lowRawNull () as rawptr
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawNull` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawIsNull`
```flux
op lowRawIsNull (as rawptr: p) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawIsNull` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawFromAddr`
```flux
op lowRawFromAddr (as int64: addr) as rawptr
```
- **Parameters**:
  - `addr` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawFromAddr` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawToAddr`
```flux
op lowRawToAddr (as rawptr: p) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawToAddr` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawAdd`
```flux
op lowRawAdd (as rawptr: p, as int64: offset_bytes) as rawptr
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `offset_bytes` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawAdd` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawDiff`
```flux
op lowRawDiff (as rawptr: a, as rawptr: b) as int64
```
- **Parameters**:
  - `a` (`rawptr`): Input argument for operation execution.
  - `b` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawDiff` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawAlloc`
```flux
op lowRawAlloc (as int64: size_bytes) as rawptr
```
- **Parameters**:
  - `size_bytes` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawAlloc` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawAllocZeroed`
```flux
op lowRawAllocZeroed (as int64: size_bytes) as rawptr
```
- **Parameters**:
  - `size_bytes` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawAllocZeroed` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawAllocAligned`
```flux
op lowRawAllocAligned (as int64: size_bytes, as int64: align_bytes) as rawptr
```
- **Parameters**:
  - `size_bytes` (`int64`): Input argument for operation execution.
  - `align_bytes` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawAllocAligned` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawRealloc`
```flux
op lowRawRealloc (as rawptr: p, as int64: new_size) as rawptr
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `new_size` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawRealloc` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawFree`
```flux
op lowRawFree (as rawptr: p) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawFree` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawLoadU8`
```flux
op lowRawLoadU8 (as rawptr: p) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawLoadU8` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawLoadI8`
```flux
op lowRawLoadI8 (as rawptr: p) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawLoadI8` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawLoadU16`
```flux
op lowRawLoadU16 (as rawptr: p) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawLoadU16` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawLoadI16`
```flux
op lowRawLoadI16 (as rawptr: p) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawLoadI16` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawLoadU32`
```flux
op lowRawLoadU32 (as rawptr: p) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawLoadU32` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawLoadI32`
```flux
op lowRawLoadI32 (as rawptr: p) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawLoadI32` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawLoadU64`
```flux
op lowRawLoadU64 (as rawptr: p) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawLoadU64` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawLoadI64`
```flux
op lowRawLoadI64 (as rawptr: p) as int64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawLoadI64` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawLoadF32`
```flux
op lowRawLoadF32 (as rawptr: p) as float64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `float64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawLoadF32` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawLoadF64`
```flux
op lowRawLoadF64 (as rawptr: p) as float64
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `float64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawLoadF64` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawLoadPtr`
```flux
op lowRawLoadPtr (as rawptr: p) as rawptr
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawLoadPtr` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStoreU8`
```flux
op lowRawStoreU8 (as rawptr: p, as int64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStoreU8` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStoreI8`
```flux
op lowRawStoreI8 (as rawptr: p, as int64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStoreI8` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStoreU16`
```flux
op lowRawStoreU16 (as rawptr: p, as int64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStoreU16` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStoreI16`
```flux
op lowRawStoreI16 (as rawptr: p, as int64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStoreI16` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStoreU32`
```flux
op lowRawStoreU32 (as rawptr: p, as int64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStoreU32` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStoreI32`
```flux
op lowRawStoreI32 (as rawptr: p, as int64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStoreI32` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStoreU64`
```flux
op lowRawStoreU64 (as rawptr: p, as int64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStoreU64` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStoreI64`
```flux
op lowRawStoreI64 (as rawptr: p, as int64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStoreI64` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStoreF32`
```flux
op lowRawStoreF32 (as rawptr: p, as float64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`float64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStoreF32` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStoreF64`
```flux
op lowRawStoreF64 (as rawptr: p, as float64: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`float64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStoreF64` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStorePtr`
```flux
op lowRawStorePtr (as rawptr: p, as rawptr: val) as bool
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
  - `val` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStorePtr` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawMemcpy`
```flux
op lowRawMemcpy (as rawptr: dst, as rawptr: src, as int64: count) as int64
```
- **Parameters**:
  - `dst` (`rawptr`): Input argument for operation execution.
  - `src` (`rawptr`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawMemcpy` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawMemmove`
```flux
op lowRawMemmove (as rawptr: dst, as rawptr: src, as int64: count) as int64
```
- **Parameters**:
  - `dst` (`rawptr`): Input argument for operation execution.
  - `src` (`rawptr`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawMemmove` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawMemset`
```flux
op lowRawMemset (as rawptr: dst, as int64: byte_val, as int64: count) as int64
```
- **Parameters**:
  - `dst` (`rawptr`): Input argument for operation execution.
  - `byte_val` (`int64`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawMemset` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawMemcmp`
```flux
op lowRawMemcmp (as rawptr: a, as rawptr: b, as int64: count) as int64
```
- **Parameters**:
  - `a` (`rawptr`): Input argument for operation execution.
  - `b` (`rawptr`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawMemcmp` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawReadCstr`
```flux
op lowRawReadCstr (as rawptr: p) as string
```
- **Parameters**:
  - `p` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `string`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawReadCstr` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawAllocCstr`
```flux
op lowRawAllocCstr (as string: s) as rawptr
```
- **Parameters**:
  - `s` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawAllocCstr` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawStrPtr`
```flux
op lowRawStrPtr (as string: s) as rawptr
```
- **Parameters**:
  - `s` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawStrPtr` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawCall0`
```flux
op lowRawCall0 (as rawptr: fn_ptr) as int64
```
- **Parameters**:
  - `fn_ptr` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawCall0` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawCall1`
```flux
op lowRawCall1 (as rawptr: fn_ptr, as int64: a0) as int64
```
- **Parameters**:
  - `fn_ptr` (`rawptr`): Input argument for operation execution.
  - `a0` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawCall1` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawCall2`
```flux
op lowRawCall2 (as rawptr: fn_ptr, as int64: a0, as int64: a1) as int64
```
- **Parameters**:
  - `fn_ptr` (`rawptr`): Input argument for operation execution.
  - `a0` (`int64`): Input argument for operation execution.
  - `a1` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawCall2` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawCall3`
```flux
op lowRawCall3 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2) as int64
```
- **Parameters**:
  - `fn_ptr` (`rawptr`): Input argument for operation execution.
  - `a0` (`int64`): Input argument for operation execution.
  - `a1` (`int64`): Input argument for operation execution.
  - `a2` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawCall3` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawCall4`
```flux
op lowRawCall4 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2, as int64: a3) as int64
```
- **Parameters**:
  - `fn_ptr` (`rawptr`): Input argument for operation execution.
  - `a0` (`int64`): Input argument for operation execution.
  - `a1` (`int64`): Input argument for operation execution.
  - `a2` (`int64`): Input argument for operation execution.
  - `a3` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawCall4` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawCall5`
```flux
op lowRawCall5 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2, as int64: a3, as int64: a4) as int64
```
- **Parameters**:
  - `fn_ptr` (`rawptr`): Input argument for operation execution.
  - `a0` (`int64`): Input argument for operation execution.
  - `a1` (`int64`): Input argument for operation execution.
  - `a2` (`int64`): Input argument for operation execution.
  - `a3` (`int64`): Input argument for operation execution.
  - `a4` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawCall5` functionality within the `LowLevelRawMemContract` domain.

##### `op lowRawCall6`
```flux
op lowRawCall6 (as rawptr: fn_ptr, as int64: a0, as int64: a1, as int64: a2, as int64: a3, as int64: a4, as int64: a5) as int64
```
- **Parameters**:
  - `fn_ptr` (`rawptr`): Input argument for operation execution.
  - `a0` (`int64`): Input argument for operation execution.
  - `a1` (`int64`): Input argument for operation execution.
  - `a2` (`int64`): Input argument for operation execution.
  - `a3` (`int64`): Input argument for operation execution.
  - `a4` (`int64`): Input argument for operation execution.
  - `a5` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRawCall6` functionality within the `LowLevelRawMemContract` domain.

### 4.13 Contract `LowLevelShiftRotateContract` (`LowLevelShiftRotate.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op lowShiftLeft`
```flux
op lowShiftLeft (as int64: value, as int64: bits) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bits` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowShiftLeft` functionality within the `LowLevelShiftRotateContract` domain.

##### `op lowShiftRight`
```flux
op lowShiftRight (as int64: value, as int64: bits) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bits` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowShiftRight` functionality within the `LowLevelShiftRotateContract` domain.

##### `op lowShiftRightLogical`
```flux
op lowShiftRightLogical (as int64: value, as int64: bits) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bits` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowShiftRightLogical` functionality within the `LowLevelShiftRotateContract` domain.

##### `op lowRotateLeft`
```flux
op lowRotateLeft (as int64: value, as int64: bits, as int64: width) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bits` (`int64`): Input argument for operation execution.
  - `width` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRotateLeft` functionality within the `LowLevelShiftRotateContract` domain.

##### `op lowRotateRight`
```flux
op lowRotateRight (as int64: value, as int64: bits, as int64: width) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bits` (`int64`): Input argument for operation execution.
  - `width` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRotateRight` functionality within the `LowLevelShiftRotateContract` domain.

##### `op lowRotateLeft64`
```flux
op lowRotateLeft64 (as int64: value, as int64: bits) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bits` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRotateLeft64` functionality within the `LowLevelShiftRotateContract` domain.

##### `op lowRotateRight64`
```flux
op lowRotateRight64 (as int64: value, as int64: bits) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bits` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRotateRight64` functionality within the `LowLevelShiftRotateContract` domain.

##### `op lowRotateLeft32`
```flux
op lowRotateLeft32 (as int64: value, as int64: bits) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bits` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRotateLeft32` functionality within the `LowLevelShiftRotateContract` domain.

##### `op lowRotateRight32`
```flux
op lowRotateRight32 (as int64: value, as int64: bits) as int64
```
- **Parameters**:
  - `value` (`int64`): Input argument for operation execution.
  - `bits` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowRotateRight32` functionality within the `LowLevelShiftRotateContract` domain.

### 4.14 Contract `LowLevelSysLibcContract` [`extern "C" from "libc"`] (`LowLevelSysLibc.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op libcMalloc`
```flux
op libcMalloc = "malloc" (as int64: size) as rawptr
```
- **Parameters**:
  - `size` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `malloc` in `libc`
- **Functional Description**:
  - Executes canonical `libcMalloc` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcCalloc`
```flux
op libcCalloc = "calloc" (as int64: count, as int64: size) as rawptr
```
- **Parameters**:
  - `count` (`int64`): Input argument for operation execution.
  - `size` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `calloc` in `libc`
- **Functional Description**:
  - Executes canonical `libcCalloc` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcRealloc`
```flux
op libcRealloc = "realloc" (as rawptr: ptr, as int64: new_size) as rawptr
```
- **Parameters**:
  - `ptr` (`rawptr`): Input argument for operation execution.
  - `new_size` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `realloc` in `libc`
- **Functional Description**:
  - Executes canonical `libcRealloc` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcFree`
```flux
op libcFree = "free" (as rawptr: ptr) as void
```
- **Parameters**:
  - `ptr` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `void`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `free` in `libc`
- **Functional Description**:
  - Executes canonical `libcFree` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcStrlen`
```flux
op libcStrlen = "strlen" (as string: s) as int64
```
- **Parameters**:
  - `s` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `strlen` in `libc`
- **Functional Description**:
  - Executes canonical `libcStrlen` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcStrcmp`
```flux
op libcStrcmp = "strcmp" (as string: a, as string: b) as int32
```
- **Parameters**:
  - `a` (`string`): Input argument for operation execution.
  - `b` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `strcmp` in `libc`
- **Functional Description**:
  - Executes canonical `libcStrcmp` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcMemcpy`
```flux
op libcMemcpy = "memcpy" (as rawptr: dst, as rawptr: src, as int64: count) as rawptr
```
- **Parameters**:
  - `dst` (`rawptr`): Input argument for operation execution.
  - `src` (`rawptr`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `memcpy` in `libc`
- **Functional Description**:
  - Executes canonical `libcMemcpy` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcMemmove`
```flux
op libcMemmove = "memmove" (as rawptr: dst, as rawptr: src, as int64: count) as rawptr
```
- **Parameters**:
  - `dst` (`rawptr`): Input argument for operation execution.
  - `src` (`rawptr`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `memmove` in `libc`
- **Functional Description**:
  - Executes canonical `libcMemmove` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcMemset`
```flux
op libcMemset = "memset" (as rawptr: dst, as int32: val, as int64: count) as rawptr
```
- **Parameters**:
  - `dst` (`rawptr`): Input argument for operation execution.
  - `val` (`int32`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `memset` in `libc`
- **Functional Description**:
  - Executes canonical `libcMemset` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcMemcmp`
```flux
op libcMemcmp = "memcmp" (as rawptr: a, as rawptr: b, as int64: count) as int32
```
- **Parameters**:
  - `a` (`rawptr`): Input argument for operation execution.
  - `b` (`rawptr`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `memcmp` in `libc`
- **Functional Description**:
  - Executes canonical `libcMemcmp` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcAbs`
```flux
op libcAbs = "abs" (as int32: x) as int32
```
- **Parameters**:
  - `x` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `abs` in `libc`
- **Functional Description**:
  - Executes canonical `libcAbs` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcPuts`
```flux
op libcPuts = "puts" (as string: s) as int32
```
- **Parameters**:
  - `s` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `puts` in `libc`
- **Functional Description**:
  - Executes canonical `libcPuts` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcPrintf`
```flux
op libcPrintf = "printf" (as string: fmt, ...) as int32
```
- **Parameters**:
  - `fmt` (`string`): Input argument for operation execution.
  - `...` (`varargs`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `printf` in `libc`
- **Functional Description**:
  - Executes canonical `libcPrintf` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcSnprintf`
```flux
op libcSnprintf = "snprintf" (as rawptr: dst, as int64: size, as string: fmt, ...) as int32
```
- **Parameters**:
  - `dst` (`rawptr`): Input argument for operation execution.
  - `size` (`int64`): Input argument for operation execution.
  - `fmt` (`string`): Input argument for operation execution.
  - `...` (`varargs`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `snprintf` in `libc`
- **Functional Description**:
  - Executes canonical `libcSnprintf` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcFflush`
```flux
op libcFflush = "fflush" (as rawptr: stream) as int32
```
- **Parameters**:
  - `stream` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `fflush` in `libc`
- **Functional Description**:
  - Executes canonical `libcFflush` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcGetenv`
```flux
op libcGetenv = "getenv" (as string: name) as rawptr
```
- **Parameters**:
  - `name` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `getenv` in `libc`
- **Functional Description**:
  - Executes canonical `libcGetenv` functionality within the `LowLevelSysLibcContract` domain.

##### `op libcExit`
```flux
op libcExit = "exit" (as int32: status) as void
```
- **Parameters**:
  - `status` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `void`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `exit` in `libc`
- **Functional Description**:
  - Executes canonical `libcExit` functionality within the `LowLevelSysLibcContract` domain.

### 4.15 Contract `LowLevelSysPosixContract` [`extern "C" from "libc"`] (`LowLevelSysPosix.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op posixGetpid`
```flux
op posixGetpid = "getpid" () as int32
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `getpid` in `libc`
- **Functional Description**:
  - Executes canonical `posixGetpid` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixGetppid`
```flux
op posixGetppid = "getppid" () as int32
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `getppid` in `libc`
- **Functional Description**:
  - Executes canonical `posixGetppid` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixUsleep`
```flux
op posixUsleep = "usleep" (as uint32: usec) as int32
```
- **Parameters**:
  - `usec` (`uint32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `usleep` in `libc`
- **Functional Description**:
  - Executes canonical `posixUsleep` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixSleep`
```flux
op posixSleep = "sleep" (as uint32: sec) as uint32
```
- **Parameters**:
  - `sec` (`uint32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `uint32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `sleep` in `libc`
- **Functional Description**:
  - Executes canonical `posixSleep` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixMmap`
```flux
op posixMmap = "mmap" (as rawptr: addr, as int64: len, as int32: prot, as int32: flags, as int32: fd, as int64: offset) as rawptr
```
- **Parameters**:
  - `addr` (`rawptr`): Input argument for operation execution.
  - `len` (`int64`): Input argument for operation execution.
  - `prot` (`int32`): Input argument for operation execution.
  - `flags` (`int32`): Input argument for operation execution.
  - `fd` (`int32`): Input argument for operation execution.
  - `offset` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `mmap` in `libc`
- **Functional Description**:
  - Executes canonical `posixMmap` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixMunmap`
```flux
op posixMunmap = "munmap" (as rawptr: addr, as int64: len) as int32
```
- **Parameters**:
  - `addr` (`rawptr`): Input argument for operation execution.
  - `len` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `munmap` in `libc`
- **Functional Description**:
  - Executes canonical `posixMunmap` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixOpen`
```flux
op posixOpen = "open" (as string: path, as int32: oflag) as int32
```
- **Parameters**:
  - `path` (`string`): Input argument for operation execution.
  - `oflag` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `open` in `libc`
- **Functional Description**:
  - Executes canonical `posixOpen` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixClose`
```flux
op posixClose = "close" (as int32: fd) as int32
```
- **Parameters**:
  - `fd` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `close` in `libc`
- **Functional Description**:
  - Executes canonical `posixClose` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixRead`
```flux
op posixRead = "read" (as int32: fd, as rawptr: buf, as int64: count) as int64
```
- **Parameters**:
  - `fd` (`int32`): Input argument for operation execution.
  - `buf` (`rawptr`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `read` in `libc`
- **Functional Description**:
  - Executes canonical `posixRead` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixWrite`
```flux
op posixWrite = "write" (as int32: fd, as rawptr: buf, as int64: count) as int64
```
- **Parameters**:
  - `fd` (`int32`): Input argument for operation execution.
  - `buf` (`rawptr`): Input argument for operation execution.
  - `count` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `write` in `libc`
- **Functional Description**:
  - Executes canonical `posixWrite` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixClockGettime`
```flux
op posixClockGettime = "clock_gettime" (as int32: clk_id, as rawptr: tp_ptr) as int32
```
- **Parameters**:
  - `clk_id` (`int32`): Input argument for operation execution.
  - `tp_ptr` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `clock_gettime` in `libc`
- **Functional Description**:
  - Executes canonical `posixClockGettime` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixGetenv`
```flux
op posixGetenv = "getenv" (as string: name) as rawptr
```
- **Parameters**:
  - `name` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `getenv` in `libc`
- **Functional Description**:
  - Executes canonical `posixGetenv` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixSocket`
```flux
op posixSocket = "socket" (as int32: domain, as int32: stype, as int32: proto) as int32
```
- **Parameters**:
  - `domain` (`int32`): Input argument for operation execution.
  - `stype` (`int32`): Input argument for operation execution.
  - `proto` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `socket` in `libc`
- **Functional Description**:
  - Executes canonical `posixSocket` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixConnect`
```flux
op posixConnect = "connect" (as int32: fd, as rawptr: addr, as uint32: addrlen) as int32
```
- **Parameters**:
  - `fd` (`int32`): Input argument for operation execution.
  - `addr` (`rawptr`): Input argument for operation execution.
  - `addrlen` (`uint32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `connect` in `libc`
- **Functional Description**:
  - Executes canonical `posixConnect` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixBind`
```flux
op posixBind = "bind" (as int32: fd, as rawptr: addr, as uint32: addrlen) as int32
```
- **Parameters**:
  - `fd` (`int32`): Input argument for operation execution.
  - `addr` (`rawptr`): Input argument for operation execution.
  - `addrlen` (`uint32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `bind` in `libc`
- **Functional Description**:
  - Executes canonical `posixBind` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixListen`
```flux
op posixListen = "listen" (as int32: fd, as int32: backlog) as int32
```
- **Parameters**:
  - `fd` (`int32`): Input argument for operation execution.
  - `backlog` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `listen` in `libc`
- **Functional Description**:
  - Executes canonical `posixListen` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixAccept`
```flux
op posixAccept = "accept" (as int32: fd, as rawptr: addr, as rawptr: addrlen) as int32
```
- **Parameters**:
  - `fd` (`int32`): Input argument for operation execution.
  - `addr` (`rawptr`): Input argument for operation execution.
  - `addrlen` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `accept` in `libc`
- **Functional Description**:
  - Executes canonical `posixAccept` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixSend`
```flux
op posixSend = "send" (as int32: fd, as rawptr: buf, as int64: len, as int32: flags) as int64
```
- **Parameters**:
  - `fd` (`int32`): Input argument for operation execution.
  - `buf` (`rawptr`): Input argument for operation execution.
  - `len` (`int64`): Input argument for operation execution.
  - `flags` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `send` in `libc`
- **Functional Description**:
  - Executes canonical `posixSend` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixRecv`
```flux
op posixRecv = "recv" (as int32: fd, as rawptr: buf, as int64: len, as int32: flags) as int64
```
- **Parameters**:
  - `fd` (`int32`): Input argument for operation execution.
  - `buf` (`rawptr`): Input argument for operation execution.
  - `len` (`int64`): Input argument for operation execution.
  - `flags` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `recv` in `libc`
- **Functional Description**:
  - Executes canonical `posixRecv` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixGetSockName`
```flux
op posixGetSockName = "getsockname" (as int32: fd, as rawptr: addr, as rawptr: addrlen) as int32
```
- **Parameters**:
  - `fd` (`int32`): Input argument for operation execution.
  - `addr` (`rawptr`): Input argument for operation execution.
  - `addrlen` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `getsockname` in `libc`
- **Functional Description**:
  - Executes canonical `posixGetSockName` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixSetSockOpt`
```flux
op posixSetSockOpt = "setsockopt" (as int32: fd, as int32: level, as int32: optname, as rawptr: optval, as uint32: optlen) as int32
```
- **Parameters**:
  - `fd` (`int32`): Input argument for operation execution.
  - `level` (`int32`): Input argument for operation execution.
  - `optname` (`int32`): Input argument for operation execution.
  - `optval` (`rawptr`): Input argument for operation execution.
  - `optlen` (`uint32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `setsockopt` in `libc`
- **Functional Description**:
  - Executes canonical `posixSetSockOpt` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixGetAddrInfo`
```flux
op posixGetAddrInfo = "getaddrinfo" (as string: node, as string: service, as rawptr: hints, as rawptr: res_ptr) as int32
```
- **Parameters**:
  - `node` (`string`): Input argument for operation execution.
  - `service` (`string`): Input argument for operation execution.
  - `hints` (`rawptr`): Input argument for operation execution.
  - `res_ptr` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `getaddrinfo` in `libc`
- **Functional Description**:
  - Executes canonical `posixGetAddrInfo` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixFreeAddrInfo`
```flux
op posixFreeAddrInfo = "freeaddrinfo" (as rawptr: res) as void
```
- **Parameters**:
  - `res` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `void`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `freeaddrinfo` in `libc`
- **Functional Description**:
  - Executes canonical `posixFreeAddrInfo` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixGetNameInfo`
```flux
op posixGetNameInfo = "getnameinfo" (as rawptr: sa, as uint32: salen, as rawptr: host, as uint32: hostlen, as rawptr: serv, as uint32: servlen, as int32: flags) as int32
```
- **Parameters**:
  - `sa` (`rawptr`): Input argument for operation execution.
  - `salen` (`uint32`): Input argument for operation execution.
  - `host` (`rawptr`): Input argument for operation execution.
  - `hostlen` (`uint32`): Input argument for operation execution.
  - `serv` (`rawptr`): Input argument for operation execution.
  - `servlen` (`uint32`): Input argument for operation execution.
  - `flags` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `getnameinfo` in `libc`
- **Functional Description**:
  - Executes canonical `posixGetNameInfo` functionality within the `LowLevelSysPosixContract` domain.

##### `op posixHtons`
```flux
op posixHtons = "htons" (as uint32: hostshort) as uint32
```
- **Parameters**:
  - `hostshort` (`uint32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `uint32`
  - 🔗 Direct FFI (`extern "C"`): calls native symbol `htons` in `libc`
- **Functional Description**:
  - Executes canonical `posixHtons` functionality within the `LowLevelSysPosixContract` domain.

### 4.16 Contract `LowLevelSysWin32Contract` [`extern "stdcall" from "kernel32.dll"`] (`LowLevelSysWin32.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op win32GetCurrentProcessId`
```flux
op win32GetCurrentProcessId = "GetCurrentProcessId" () as uint32
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `uint32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `GetCurrentProcessId` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32GetCurrentProcessId` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32GetCurrentThreadId`
```flux
op win32GetCurrentThreadId = "GetCurrentThreadId" () as uint32
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `uint32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `GetCurrentThreadId` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32GetCurrentThreadId` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32GetLastError`
```flux
op win32GetLastError = "GetLastError" () as uint32
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `uint32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `GetLastError` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32GetLastError` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32SetLastError`
```flux
op win32SetLastError = "SetLastError" (as uint32: err) as void
```
- **Parameters**:
  - `err` (`uint32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `void`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `SetLastError` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32SetLastError` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32GetTickCount64`
```flux
op win32GetTickCount64 = "GetTickCount64" () as uint64
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `uint64`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `GetTickCount64` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32GetTickCount64` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32Sleep`
```flux
op win32Sleep = "Sleep" (as uint32: ms) as void
```
- **Parameters**:
  - `ms` (`uint32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `void`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `Sleep` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32Sleep` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32VirtualAlloc`
```flux
op win32VirtualAlloc = "VirtualAlloc" (as rawptr: addr, as int64: size, as uint32: alloc_type, as uint32: protect) as rawptr
```
- **Parameters**:
  - `addr` (`rawptr`): Input argument for operation execution.
  - `size` (`int64`): Input argument for operation execution.
  - `alloc_type` (`uint32`): Input argument for operation execution.
  - `protect` (`uint32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `VirtualAlloc` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32VirtualAlloc` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32VirtualFree`
```flux
op win32VirtualFree = "VirtualFree" (as rawptr: addr, as int64: size, as uint32: free_type) as bool
```
- **Parameters**:
  - `addr` (`rawptr`): Input argument for operation execution.
  - `size` (`int64`): Input argument for operation execution.
  - `free_type` (`uint32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `VirtualFree` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32VirtualFree` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32GetStdHandle`
```flux
op win32GetStdHandle = "GetStdHandle" (as int32: std_handle) as rawptr
```
- **Parameters**:
  - `std_handle` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `GetStdHandle` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32GetStdHandle` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32WriteFile`
```flux
op win32WriteFile = "WriteFile" (as rawptr: hfile, as rawptr: buf, as uint32: n_bytes, as rawptr: written_ptr, as rawptr: overlapped) as bool
```
- **Parameters**:
  - `hfile` (`rawptr`): Input argument for operation execution.
  - `buf` (`rawptr`): Input argument for operation execution.
  - `n_bytes` (`uint32`): Input argument for operation execution.
  - `written_ptr` (`rawptr`): Input argument for operation execution.
  - `overlapped` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `WriteFile` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32WriteFile` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32CloseHandle`
```flux
op win32CloseHandle = "CloseHandle" (as rawptr: hobj) as bool
```
- **Parameters**:
  - `hobj` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `CloseHandle` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32CloseHandle` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32LoadLibraryA`
```flux
op win32LoadLibraryA = "LoadLibraryA" (as string: lib_name) as rawptr
```
- **Parameters**:
  - `lib_name` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `LoadLibraryA` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32LoadLibraryA` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32GetProcAddress`
```flux
op win32GetProcAddress = "GetProcAddress" (as rawptr: hmod, as string: proc_name) as rawptr
```
- **Parameters**:
  - `hmod` (`rawptr`): Input argument for operation execution.
  - `proc_name` (`string`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `GetProcAddress` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32GetProcAddress` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32FreeLibrary`
```flux
op win32FreeLibrary = "FreeLibrary" (as rawptr: hmod) as bool
```
- **Parameters**:
  - `hmod` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `FreeLibrary` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32FreeLibrary` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32QueryPerformanceCounter`
```flux
op win32QueryPerformanceCounter = "QueryPerformanceCounter" (as rawptr: out_counter) as bool
```
- **Parameters**:
  - `out_counter` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `QueryPerformanceCounter` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32QueryPerformanceCounter` functionality within the `LowLevelSysWin32Contract` domain.

##### `op win32QueryPerformanceFrequency`
```flux
op win32QueryPerformanceFrequency = "QueryPerformanceFrequency" (as rawptr: out_freq) as bool
```
- **Parameters**:
  - `out_freq` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `bool`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `QueryPerformanceFrequency` in `kernel32.dll`
- **Functional Description**:
  - Executes canonical `win32QueryPerformanceFrequency` functionality within the `LowLevelSysWin32Contract` domain.

### 4.17 Contract `LowLevelSysWinSockContract` [`extern "stdcall" from "ws2_32.dll"`] (`LowLevelSysWin32.fdsl`)

| Operation | Formal Signature | Return Type |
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

#### Operation Technical Specifications:

##### `op win32WsaStartup`
```flux
op win32WsaStartup = "WSAStartup" (as uint32: version, as rawptr: wsa_data) as int32
```
- **Parameters**:
  - `version` (`uint32`): Input argument for operation execution.
  - `wsa_data` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `WSAStartup` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32WsaStartup` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32WsaCleanup`
```flux
op win32WsaCleanup = "WSACleanup" () as int32
```
- **Parameters**:
  - *None (operation accepts no arguments).*
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `WSACleanup` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32WsaCleanup` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32GetAddrInfo`
```flux
op win32GetAddrInfo = "getaddrinfo" (as string: node, as string: service, as rawptr: hints, as rawptr: res_ptr) as int32
```
- **Parameters**:
  - `node` (`string`): Input argument for operation execution.
  - `service` (`string`): Input argument for operation execution.
  - `hints` (`rawptr`): Input argument for operation execution.
  - `res_ptr` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `getaddrinfo` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32GetAddrInfo` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32FreeAddrInfo`
```flux
op win32FreeAddrInfo = "freeaddrinfo" (as rawptr: res) as void
```
- **Parameters**:
  - `res` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `void`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `freeaddrinfo` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32FreeAddrInfo` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32GetNameInfo`
```flux
op win32GetNameInfo = "getnameinfo" (as rawptr: sa, as int32: salen, as rawptr: host, as uint32: hostlen, as rawptr: serv, as uint32: servlen, as int32: flags) as int32
```
- **Parameters**:
  - `sa` (`rawptr`): Input argument for operation execution.
  - `salen` (`int32`): Input argument for operation execution.
  - `host` (`rawptr`): Input argument for operation execution.
  - `hostlen` (`uint32`): Input argument for operation execution.
  - `serv` (`rawptr`): Input argument for operation execution.
  - `servlen` (`uint32`): Input argument for operation execution.
  - `flags` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `getnameinfo` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32GetNameInfo` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32Socket`
```flux
op win32Socket = "socket" (as int32: af, as int32: stype, as int32: proto) as int64
```
- **Parameters**:
  - `af` (`int32`): Input argument for operation execution.
  - `stype` (`int32`): Input argument for operation execution.
  - `proto` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `socket` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32Socket` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32Bind`
```flux
op win32Bind = "bind" (as int64: sock, as rawptr: addr, as int32: namelen) as int32
```
- **Parameters**:
  - `sock` (`int64`): Input argument for operation execution.
  - `addr` (`rawptr`): Input argument for operation execution.
  - `namelen` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `bind` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32Bind` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32Connect`
```flux
op win32Connect = "connect" (as int64: sock, as rawptr: addr, as int32: namelen) as int32
```
- **Parameters**:
  - `sock` (`int64`): Input argument for operation execution.
  - `addr` (`rawptr`): Input argument for operation execution.
  - `namelen` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `connect` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32Connect` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32Send`
```flux
op win32Send = "send" (as int64: sock, as rawptr: buf, as int32: len, as int32: flags) as int32
```
- **Parameters**:
  - `sock` (`int64`): Input argument for operation execution.
  - `buf` (`rawptr`): Input argument for operation execution.
  - `len` (`int32`): Input argument for operation execution.
  - `flags` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `send` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32Send` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32Recv`
```flux
op win32Recv = "recv" (as int64: sock, as rawptr: buf, as int32: len, as int32: flags) as int32
```
- **Parameters**:
  - `sock` (`int64`): Input argument for operation execution.
  - `buf` (`rawptr`): Input argument for operation execution.
  - `len` (`int32`): Input argument for operation execution.
  - `flags` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `recv` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32Recv` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32CloseSocket`
```flux
op win32CloseSocket = "closesocket" (as int64: sock) as int32
```
- **Parameters**:
  - `sock` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `closesocket` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32CloseSocket` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32GetSockName`
```flux
op win32GetSockName = "getsockname" (as int64: sock, as rawptr: addr, as rawptr: namelen) as int32
```
- **Parameters**:
  - `sock` (`int64`): Input argument for operation execution.
  - `addr` (`rawptr`): Input argument for operation execution.
  - `namelen` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `getsockname` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32GetSockName` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32SetSockOpt`
```flux
op win32SetSockOpt = "setsockopt" (as int64: sock, as int32: level, as int32: optname, as rawptr: optval, as int32: optlen) as int32
```
- **Parameters**:
  - `sock` (`int64`): Input argument for operation execution.
  - `level` (`int32`): Input argument for operation execution.
  - `optname` (`int32`): Input argument for operation execution.
  - `optval` (`rawptr`): Input argument for operation execution.
  - `optlen` (`int32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `setsockopt` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32SetSockOpt` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32Select`
```flux
op win32Select = "select" (as int32: nfds, as rawptr: rfds, as rawptr: wfds, as rawptr: efds, as rawptr: timeout) as int32
```
- **Parameters**:
  - `nfds` (`int32`): Input argument for operation execution.
  - `rfds` (`rawptr`): Input argument for operation execution.
  - `wfds` (`rawptr`): Input argument for operation execution.
  - `efds` (`rawptr`): Input argument for operation execution.
  - `timeout` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `select` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32Select` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32IoctlSocket`
```flux
op win32IoctlSocket = "ioctlsocket" (as int64: sock, as int32: cmd, as rawptr: argp) as int32
```
- **Parameters**:
  - `sock` (`int64`): Input argument for operation execution.
  - `cmd` (`int32`): Input argument for operation execution.
  - `argp` (`rawptr`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `ioctlsocket` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32IoctlSocket` functionality within the `LowLevelSysWinSockContract` domain.

##### `op win32Htons`
```flux
op win32Htons = "htons" (as uint32: hostshort) as uint32
```
- **Parameters**:
  - `hostshort` (`uint32`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `uint32`
  - 🔗 Direct FFI (`extern "stdcall"`): calls native symbol `htons` in `ws2_32.dll`
- **Functional Description**:
  - Executes canonical `win32Htons` functionality within the `LowLevelSysWinSockContract` domain.

### 4.18 Contract `LowLevelTlsContract` (`LowLevelTls.fdsl`)

| Operation | Formal Signature | Return Type |
|---|---|---|
| `lowTlsBufferPtr` | `op lowTlsBufferPtr (as int64: slot_id, as int64: min_size) as rawptr` | `rawptr` |
| `lowTlsGetI64` | `op lowTlsGetI64 (as int64: slot_id) as int64` | `int64` |
| `lowTlsSetI64` | `op lowTlsSetI64 (as int64: slot_id, as int64: val) as int64` | `int64` |

#### Operation Technical Specifications:

##### `op lowTlsBufferPtr`
```flux
op lowTlsBufferPtr (as int64: slot_id, as int64: min_size) as rawptr
```
- **Parameters**:
  - `slot_id` (`int64`): Input argument for operation execution.
  - `min_size` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `rawptr`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowTlsBufferPtr` functionality within the `LowLevelTlsContract` domain.

##### `op lowTlsGetI64`
```flux
op lowTlsGetI64 (as int64: slot_id) as int64
```
- **Parameters**:
  - `slot_id` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowTlsGetI64` functionality within the `LowLevelTlsContract` domain.

##### `op lowTlsSetI64`
```flux
op lowTlsSetI64 (as int64: slot_id, as int64: val) as int64
```
- **Parameters**:
  - `slot_id` (`int64`): Input argument for operation execution.
  - `val` (`int64`): Input argument for operation execution.
- **Return and Emission**:
  - Return data type: `int64`
  - ✅ Emits `nice` with status message `"ok"`
- **Functional Description**:
  - Executes canonical `lowTlsSetI64` functionality within the `LowLevelTlsContract` domain.

---

## 5. Canonical Usage Examples in TheFlux

The following snippet illustrates importing and utilizing the library in a TheFlux program:

```flux
# Canonical Usage Example for LowLevelStdLib
use LowLevelStdLib

program (ExampleOfLowLevelStdLib) {
      println("==================================================")
      println("  Standard Library Demonstration: LowLevelStdLib")
      println("==================================================")

      # Invoking canonical operation
      mut as data: result = LowLevelStdLib::lowSwapBytes32(0x12345678)
      println("Obtained result: " + result)

      println("Execution completed successfully.")
}
```

---

> [!TIP]
> For the complete unified architecture across all standard libraries, consult the master [StdLibs.md](../StdLibs.md) reference.
