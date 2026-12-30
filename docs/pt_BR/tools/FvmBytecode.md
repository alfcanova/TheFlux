# 📜 Especificação Binária `FLXB v2` e Catálogo dos 68 Opcodes (`FvmOpV2`)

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
