# 📜 Binary Format `FLXB v2` Specification & 68-Opcode Catalog (`FvmOpV2`)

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
