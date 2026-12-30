# 📋 Official Architecture & Diagnostic Errors Catalog — TheFlux

> **Status**: ✅ Synchronized on `v1.2.0` (89 YAML diagnostics + 10 legacy codes in `CompilerLib`)
> **Single Source of Truth**: [`docs/en/keywords/KW_*.yaml`](keywords/) & [`DiagnosticCatalog.fdsl`](../../src/CompilerLib/semantic/DiagnosticCatalog.fdsl)
> **Objective**: Authoritative reference of the self-hosted TheFlux compiler diagnostic architecture, error conventions, complete catalog of all **89 official codes** with prescriptive hints (`hint:`), and EBNF diagnostic mapping.

---

## 🎯 1. Scope and Design Guidelines for the Error System

### 1.1 Universal Coverage Across the 9 Error Families
TheFlux categorizes all lexical, syntactic, semantic, type, ownership, concurrency, runtime, and polyglot compilation/execution issues across **9 canonical families**:

| Class | Family | Range | Description | Primary Responsibilities |
| :---: | :--- | :---: | :--- | :--- |
| **0xx** | **`LEX`** | `001–099` | Lexical Analysis and Tokenization | Unterminated strings/comments, invalid non-ASCII characters, forbidden tabs (`\t`), numeric literal formatting, and lowercase boolean enforcement (`LEX010`). |
| **1xx** | **`SYN`** | `100–199` | Syntax and Grammatical Structure | Unexpected tokens, unbalanced delimiters, canonical collection syntax (`tensor`, `list`, `set`), missing `==>` connector, and malformed declarations. |
| **2xx** | **`IMP`** | `200–299` | Modules and Import Resolution | Missing `.fdsl` files, cyclic dependencies, private operation access violations (`_op`), and alias collisions. |
| **3xx / 0xx** | **`SEM`** | `016–019, 300–399` | Semantic Analysis, FFI, and Target Guards | Naming conventions (*PascalCase*, *camelCase*, *snake_case*, *SCREAMING_SNAKE*), required `imut` initializers, contract completeness, `unsafe` block guard (`SEM017`), WebAssembly CPU/host guards (`SEM018`, `SEM019`), and freestanding mode (`SEM016`). |
| **4xx** | **`TYP`** | `400–499` | Type System and Static Typing | Directional type-mismatch matrix (e.g., `int` receiving `float` vs `float` receiving `complex`), `emit` return compatibility, and invalid casts. |
| **5xx** | **`OWN`** | `500–599` | Memory Ownership and Mutability | Reassignment to immutable variables/fields (`imut`), use-after-move, exclusive borrow conflicts, and forbidden immutable dynamic collections. |
| **6xx** | **`CON`** | `600–699` | Concurrency, Actors, and State Machines (FSM) | Invalid FSM transitions, sending on closed channels, and agent mailbox overflows. |
| **7xx** | **`RT`** | `700–799` | Native Runtime Execution | Division by zero, 1-based collection out-of-bounds, decompression quota exhaustion (`DecompressQuota`), stack overflow, OOM, and math domain bounds. |
| **8xx / POLY** | **`POLY`** | `001–003` | Foreign Units and Polyglot Toolchains | Missing native compiler toolchain on host PATH (`POLY001`), foreign source compilation or C-ABI invocation failure (`POLY002`), and target rejection on WebAssembly (`POLY003`). |

### 1.2 Principle of Violated Expectation
Diagnostics follow the **Principle of Violated Expectation**: each code resides on the keyword YAML defining the expected rule (`unsafe` for `SEM017`, `extern` for `SEM019`, `inline` for `SEM018`, `foreign` for `POLY001..003`, `program` for `SEM016`).

### 1.3 Canonical Diagnostic Format
All compiler stages in [`bin/fluxc`](../../src/main.flux) and runtimes format diagnostics in a uniform structure:

```text
<file>:<line>,<col> -> [<CODE> - <MNEMONIC>]: <MESSAGE>
  💡 Hint: <actionable text guiding remediation>
```

---

## ⚡ 2. Self-Hosted FDSL Architecture and CI Validation

In **v1.2.0**, the historical Python prototype (`flux_proto`) is completely superseded by the self-hosted compiler in [`src/CompilerLib/`](../../src/CompilerLib/) and the pure-Rust native runtime in [`runtime/crates/fluxrt/`](../../runtime/crates/fluxrt/):

1. **Bilingual Declarative Catalog**: Canonical error definitions (`trigger`, `message`, `hint`, `example_bad`, `example_good`) live in [`docs/pt_BR/keywords/KW_*.yaml`](keywords/) and [`docs/en/keywords/KW_*.yaml`](keywords/).
2. **Self-Hosted Compiler (`CompilerLib`)**: [`DiagnosticCatalog.fdsl`](../../src/CompilerLib/semantic/DiagnosticCatalog.fdsl) implements `diagnosticCreate`, `diagnosticFormat`, `diagnosticExplain`, `diagnosticGetHeader`, `diagnosticGetHint`, `diagnosticGetMnemonic`, and `diagnosticGetMessage` consumed by [`src/main.flux`](../../src/main.flux), alongside semantic/lowering checkers (`SemanticCore.fdsl`, `PolyglotToolchain.fdsl`, `ForeignUnitExtractor.fdsl`, `Was*Lowering.fdsl`, `VmCompiler.fdsl`, `InterpBackend.fdsl`).
3. **Automated Catalog Validator ([`scripts/docs/sync_errors_catalog.py`](../../scripts/docs/sync_errors_catalog.py))**: Runs inside `build_docs.py` to enforce 1:1 PT↔EN parity, 100% mandatory `hint:` fields, global uniqueness, and consistency with `DiagnosticCatalog.fdsl`, regenerating `docs/pt_BR/Errors.md` and `docs/en/Errors.md`.
4. **CLI Self-Help (`fluxc --explain`)**: `bin\fluxc.exe --explain SEM017` prints instant actionable guidance directly in the terminal.

---

## 📐 3. Standard Structure of the YAML `errors:` Section

Every `KW_*.yaml` declaring diagnostics requires all of the following fields:
- `code`: Standard `<FAMILY><3 digits>` identifier (e.g., `LEX003`, `SEM017`, `POLY001`, `TYP401`).
- `mnemonic`: Canonical `SCREAMING_SNAKE_CASE` constant name.
- `severity`: `Error`, `Warning`, or `Suggestion`.
- `trigger`: Exact trigger condition in compiler/runtime.
- `message`: Canonical compiler message.
- `hint`: **Mandatory**. Concrete corrective action.
- `example_bad` / `example_good`: Minimal reproduction and fix snippets.

---

## 📊 4. Summary Matrix of 89 Cataloged Errors (By Family)

| Code | Mnemonic | Severity | Default Message | Source File |
| :--- | :--- | :---: | :--- | :--- |
| `LEX001` | `INVALID_HASH_COMMENT` | Error | Invalid '#' character: expected '#L' for line comment, '#B...B#' for block, or '#D...D#' for docstring | [`KW_comments.yaml`](keywords/KW_comments.yaml) |
| `LEX002` | `UNTERMINATED_STRING` | Error | Unterminated string literal before end of line | [`KW_LITERAL_string.yaml`](keywords/KW_LITERAL_string.yaml) |
| `LEX003` | `TABULATION_ERROR` | Error | Tabulation character '\t' is prohibited in TheFlux source code; use multiples of 3 spaces | [`KW_comments.yaml`](keywords/KW_comments.yaml) |
| `LEX004` | `NON_ASCII_CHARACTER` | Error | Invalid non-ASCII character in source code | [`KW_LITERAL_string.yaml`](keywords/KW_LITERAL_string.yaml) |
| `LEX005` | `UNTERMINATED_DOCSTRING` | Error | Docstring opened with '#D' was not closed before end of file | [`KW_comments.yaml`](keywords/KW_comments.yaml) |
| `LEX006` | `UNTERMINATED_BLOCK_COMMENT` | Error | Block comment opened with '#B' was not closed before end of file | [`KW_comments.yaml`](keywords/KW_comments.yaml) |
| `LEX007` | `INVALID_NUMBER_FORMAT` | Error | Malformed floating point literal | [`KW_LITERAL_float.yaml`](keywords/KW_LITERAL_float.yaml) |
| `LEX010` | `BOOL_INVALID_LITERAL_CASING` | Error | Invalid boolean literal casing; expected strictly 'true' or 'false' in lowercase | [`KW_LITERAL_bool.yaml`](keywords/KW_LITERAL_bool.yaml) |
| `SYN100` | `UNEXPECTED_TOKEN` | Error | Unexpected token in declaration | [`KW_program.yaml`](keywords/KW_program.yaml) |
| `SYN105` | `MUT_MISSING_AS_KEYWORD` | Error | Missing 'as' keyword in typed variable declaration | [`KW_mut.yaml`](keywords/KW_mut.yaml) |
| `SYN120` | `ROUTE_EXPECTED_DOUBLE_ARROW` | Error | Expected '==>' after condition in route branch | [`KW_route.yaml`](keywords/KW_route.yaml) |
| `SYN130` | `CONTRACT_OP_CANNOT_HAVE_BODY` | Error | Operations within 'contract' define signatures only and cannot have execution bodies | [`KW_contract.yaml`](keywords/KW_contract.yaml) |
| `SYN140` | `UNCLOSED_DELIMITER` | Error | Unbalanced delimiter: expected matching closing delimiter | [`KW_program.yaml`](keywords/KW_program.yaml) |
| `SYN150` | `TENSOR_REQUIRES_SHAPE` | Error | Tensor requires dimension shape and element type: 'tensor[D1, D2, ...] of <type>' | [`KW_TYPE_tensor.yaml`](keywords/KW_TYPE_tensor.yaml) |
| `SYN151` | `TENSOR_REQUIRES_OF_TYPE` | Error | Tensor literal dimensions do not match the declared tensor shape | [`KW_TYPE_tensor.yaml`](keywords/KW_TYPE_tensor.yaml) |
| `SYN160` | `LIST_REQUIRES_OF_TYPE` | Error | List declaration requires element type: 'list of <type>' | [`KW_TYPE_list.yaml`](keywords/KW_TYPE_list.yaml) |
| `SYN161` | `SET_REQUIRES_OF_TYPE` | Error | Set declaration requires element type: 'set of <type>' | [`KW_TYPE_set.yaml`](keywords/KW_TYPE_set.yaml) |
| `IMP201` | `MODULE_NOT_FOUND` | Error | Imported module or file not found on disk | [`KW_use.yaml`](keywords/KW_use.yaml) |
| `IMP202` | `CIRCULAR_IMPORT` | Error | Circular dependency detected among imported modules | [`KW_use.yaml`](keywords/KW_use.yaml) |
| `IMP203` | `PRIVATE_OP_ACCESS` | Error | Cannot access private operation; operations prefixed with '_' are private to their module | [`KW_use.yaml`](keywords/KW_use.yaml) |
| `IMP204` | `DUPLICATE_IMPORT_ALIAS` | Error | Import alias conflict: identifier already in use by another module | [`KW_use.yaml`](keywords/KW_use.yaml) |
| `SEM016` | `FREESTANDING_FORBIDDEN_FEATURE` | Error | Feature not allowed in freestanding / runtime-free static library mode | [`KW_program.yaml`](keywords/KW_program.yaml) |
| `SEM017` | `UNSAFE_REQUIRED` | Error | Low-level memory, atomic, or FFI/ASM operation requires an explicit 'unsafe { ... }' block | [`KW_unsafe.yaml`](keywords/KW_unsafe.yaml) |
| `SEM018` | `WASM_UNSUPPORTED_HW_OP` | Error | Physical CPU instructions or `inline "asm"` are not supported on this compilation target (e.g., WebAssembly Sandbox) | [`KW_inline.yaml`](keywords/KW_inline.yaml) |
| `SEM019` | `WASM_UNSUPPORTED_HOST_ABI` | Error | Host OS native APIs and ABI contracts are not supported on WebAssembly targets (wat-*/was-*) | [`KW_extern.yaml`](keywords/KW_extern.yaml) |
| `SEM301` | `INT_LITERAL_OUT_OF_RANGE` | Error | Integer literal value out of range for the specified integer type | [`KW_TYPE_int.yaml`](keywords/KW_TYPE_int.yaml) |
| `SEM303` | `UNDEFINED_IDENTIFIER` | Error | Undefined identifier; variable must be declared before assignment | [`KW_mut.yaml`](keywords/KW_mut.yaml) |
| `SEM304` | `DUPLICATE_IDENTIFIER` | Error | Identifier already declared in the current scope | [`KW_mut.yaml`](keywords/KW_mut.yaml) |
| `SEM305` | `IMMUT_REQUIRES_INITIALIZER` | Error | Immutable variable requires mandatory initial value during declaration | [`KW_imut.yaml`](keywords/KW_imut.yaml) |
| `SEM306` | `MUT_IDENTIFIER_SNAKE_CASE` | Warning | Mutable variable name must strictly follow snake_case convention | [`KW_mut.yaml`](keywords/KW_mut.yaml) |
| `SEM307` | `IMMUT_IDENTIFIER_SCREAMING_SNAKE` | Warning | Immutable variable name must strictly follow SCREAMING_SNAKE_CASE convention | [`KW_imut.yaml`](keywords/KW_imut.yaml) |
| `SEM310` | `PROGRAM_NAME_PASCAL_CASE` | Error | Statements not allowed at root file level; code must reside inside 'program', 'function', or 'agent' | [`KW_program.yaml`](keywords/KW_program.yaml) |
| `SEM311` | `PROGRAM_PROHIBITED_IN_FDSL` | Error | Multiple 'program' blocks in the same file; only one entry point is allowed per file | [`KW_program.yaml`](keywords/KW_program.yaml) |
| `SEM312` | `PROGRAM_MISSING_IN_FLUX` | Error | Program name must follow PascalCase and match file stem | [`KW_program.yaml`](keywords/KW_program.yaml) |
| `SEM320` | `ROUTE_WILDCARD_NOT_LAST` | Error | Wildcard branch '_' must be the last branch in a route statement | [`KW_route.yaml`](keywords/KW_route.yaml) |
| `SEM330` | `CONTRACT_NAME_PASCAL_CASE` | Error | Contract name must strictly follow PascalCase convention | [`KW_contract.yaml`](keywords/KW_contract.yaml) |
| `SEM331` | `CONTRACT_OP_CAMEL_CASE` | Error | Contract operation name must strictly follow camelCase convention | [`KW_contract.yaml`](keywords/KW_contract.yaml) |
| `SEM340` | `AGENT_MISSING_CONTRACT_OP` | Error | Agent missing contract operation implementation | [`KW_agent.yaml`](keywords/KW_agent.yaml) |
| `SEM341` | `AGENT_NAME_PASCAL_CASE` | Error | Agent name must strictly follow PascalCase convention | [`KW_agent.yaml`](keywords/KW_agent.yaml) |
| `SEM342` | `AGENT_PROHIBITED_IN_FLUX_FILE` | Error | Agent declarations are prohibited in .flux files; agents must reside in .fdsl modules | [`KW_agent.yaml`](keywords/KW_agent.yaml) |
| `SEM350` | `EMIT_INVALID_CHANNEL` | Error | Invalid emit channel; expected 'nice' for success or 'fail' for failure | [`KW_emit.yaml`](keywords/KW_emit.yaml) |
| `SEM351` | `EMIT_NON_TERMINAL_STATEMENT` | Error | Unreachable code: emit is terminal and exits the current operation/function | [`KW_emit.yaml`](keywords/KW_emit.yaml) |
| `SEM360` | `STRUCT_NAME_PASCAL_CASE` | Error | Struct name must strictly follow PascalCase convention | [`KW_struct.yaml`](keywords/KW_struct.yaml) |
| `SEM361` | `STRUCT_UNKNOWN_FIELD` | Error | Unknown struct field: field not declared in struct schema | [`KW_struct.yaml`](keywords/KW_struct.yaml) |
| `SEM362` | `STRUCT_MUTABLE_FIELD_SNAKE_CASE` | Warning | Mutable struct field name must strictly follow snake_case convention | [`KW_struct.yaml`](keywords/KW_struct.yaml) |
| `SEM363` | `STRUCT_IMMUTABLE_FIELD_SCREAMING_SNAKE` | Warning | Immutable struct field name must strictly follow SCREAMING_SNAKE_CASE convention | [`KW_struct.yaml`](keywords/KW_struct.yaml) |
| `SEM370` | `ENUM_NAME_PASCAL_CASE` | Error | Enum name must strictly follow PascalCase convention | [`KW_enum.yaml`](keywords/KW_enum.yaml) |
| `SEM371` | `ENUM_UNKNOWN_VARIANT` | Error | Unknown enum variant: variant not declared in enum schema | [`KW_enum.yaml`](keywords/KW_enum.yaml) |
| `SEM372` | `ENUM_VARIANT_PASCAL_CASE` | Error | Enum variant name must strictly follow PascalCase convention | [`KW_enum.yaml`](keywords/KW_enum.yaml) |
| `TYP401` | `EXPECT_INT_GOT_FLOAT` | Error | Expected integer (int), got float | [`KW_TYPE_int.yaml`](keywords/KW_TYPE_int.yaml) |
| `TYP402` | `EXPECT_INT_GOT_COMPLEX` | Error | Expected integer (int), got complex | [`KW_TYPE_int.yaml`](keywords/KW_TYPE_int.yaml) |
| `TYP403` | `EXPECT_INT_GOT_STRING` | Error | Expected integer (int), got string | [`KW_TYPE_int.yaml`](keywords/KW_TYPE_int.yaml) |
| `TYP404` | `EXPECT_INT_GOT_BOOL` | Error | Expected integer (int), got bool | [`KW_TYPE_int.yaml`](keywords/KW_TYPE_int.yaml) |
| `TYP411` | `EXPECT_COMPLEX_GOT_INT` | Error | Expected complex, got integer (int) | [`KW_TYPE_complex.yaml`](keywords/KW_TYPE_complex.yaml) |
| `TYP412` | `EXPECT_COMPLEX_GOT_FLOAT` | Error | Expected complex, got float | [`KW_TYPE_complex.yaml`](keywords/KW_TYPE_complex.yaml) |
| `TYP413` | `EXPECT_COMPLEX_GOT_STRING` | Error | Expected complex, got string | [`KW_TYPE_complex.yaml`](keywords/KW_TYPE_complex.yaml) |
| `TYP414` | `EXPECT_COMPLEX_GOT_BOOL` | Error | Expected complex, got bool | [`KW_TYPE_complex.yaml`](keywords/KW_TYPE_complex.yaml) |
| `TYP421` | `EXPECT_FLOAT_GOT_COMPLEX` | Error | Expected float, got complex | [`KW_TYPE_float.yaml`](keywords/KW_TYPE_float.yaml) |
| `TYP422` | `EXPECT_FLOAT_GOT_STRING` | Error | Expected float, got string | [`KW_TYPE_float.yaml`](keywords/KW_TYPE_float.yaml) |
| `TYP423` | `EXPECT_FLOAT_GOT_BOOL` | Error | Expected float, got bool | [`KW_TYPE_float.yaml`](keywords/KW_TYPE_float.yaml) |
| `TYP431` | `EXPECT_STRING_GOT_INT` | Error | Expected string, got integer (int) | [`KW_TYPE_string.yaml`](keywords/KW_TYPE_string.yaml) |
| `TYP432` | `EXPECT_STRING_GOT_FLOAT` | Error | Expected string, got float | [`KW_TYPE_string.yaml`](keywords/KW_TYPE_string.yaml) |
| `TYP433` | `EXPECT_STRING_GOT_COMPLEX` | Error | Expected string, got complex | [`KW_TYPE_string.yaml`](keywords/KW_TYPE_string.yaml) |
| `TYP434` | `EXPECT_STRING_GOT_BOOL` | Error | Expected string, got bool | [`KW_TYPE_string.yaml`](keywords/KW_TYPE_string.yaml) |
| `TYP441` | `EXPECT_BOOL_GOT_INT` | Error | Expected bool, got integer (int) | [`KW_LITERAL_bool.yaml`](keywords/KW_LITERAL_bool.yaml) |
| `TYP442` | `EXPECT_BOOL_GOT_STRING` | Error | Expected bool, got string | [`KW_LITERAL_bool.yaml`](keywords/KW_LITERAL_bool.yaml) |
| `TYP443` | `EXPECT_BOOL_GOT_FLOAT` | Error | Expected bool, got float | [`KW_LITERAL_bool.yaml`](keywords/KW_LITERAL_bool.yaml) |
| `TYP450` | `EMIT_RETURN_TYPE_MISMATCH` | Error | Emitted value type does not match operation declared return type | [`KW_emit.yaml`](keywords/KW_emit.yaml) |
| `TYP499` | `TYPE_MISMATCH_GENERIC` | Error | Generic type mismatch: types are incompatible | [`KW_program.yaml`](keywords/KW_program.yaml) |
| `OWN501` | `CANNOT_MUTATE_IMMUTABLE` | Error | Cannot mutate immutable variable; variable declared with 'imut' is read-only | [`KW_imut.yaml`](keywords/KW_imut.yaml) |
| `OWN502` | `CANNOT_MUTATE_IMMUT_FIELD` | Error | Struct field is immutable and cannot be reassigned | [`KW_imut.yaml`](keywords/KW_imut.yaml) |
| `OWN503` | `USE_AFTER_MOVE` | Error | Use of moved value; variable has transferred ownership and can no longer be accessed | [`KW_borrow.yaml`](keywords/KW_borrow.yaml) |
| `OWN504` | `MUTABLE_BORROW_CONFLICT` | Error | Mutable borrow conflict: variable already borrowed exclusively | [`KW_borrow.yaml`](keywords/KW_borrow.yaml) |
| `OWN505` | `COLLECTION_CANNOT_BE_IMMUTABLE` | Error | Dynamic collections cannot be immutable; use 'mut as list of <type>:' | [`KW_TYPE_list.yaml`](keywords/KW_TYPE_list.yaml) |
| `CON601` | `FSM_INVALID_STATE_TRANSITION` | Error | Invalid FSM state transition: target state not permitted from current state | [`KW_spawn.yaml`](keywords/KW_spawn.yaml) |
| `CON602` | `CHANNEL_SEND_ON_CLOSED` | Error | Cannot send on closed channel: channel is no longer accepting messages | [`KW_spawn.yaml`](keywords/KW_spawn.yaml) |
| `CON603` | `AGENT_MAILBOX_OVERFLOW` | Error | Agent mailbox overflow: maximum pending messages capacity exceeded | [`KW_agent.yaml`](keywords/KW_agent.yaml) |
| `RT701` | `DIVISION_BY_ZERO` | Error | Division by zero in runtime | [`KW_OP_arithmetic.yaml`](keywords/KW_OP_arithmetic.yaml) |
| `RT702` | `INDEX_OUT_OF_BOUNDS` | Error | Index out of collection bounds (1-based indexing) | [`KW_TYPE_list.yaml`](keywords/KW_TYPE_list.yaml) |
| `RT703` | `DECOMPRESS_QUOTA_EXCEEDED` | Error | Decompression quota exceeded in runtime (security limit violated) | [`KW_keep.yaml`](keywords/KW_keep.yaml) |
| `RT704` | `STACK_OVERFLOW` | Error | Execution stack overflow (Stack Overflow): excessive recursion without termination condition | [`KW_infinite.yaml`](keywords/KW_infinite.yaml) |
| `RT705` | `OUT_OF_MEMORY` | Error | Out of memory: insufficient memory to allocate object in runtime | [`KW_TYPE_tensor.yaml`](keywords/KW_TYPE_tensor.yaml) |
| `RT706` | `MATH_DOMAIN_LOG` | Error | Argument out of logarithm domain: expected x > 0 | [`KW_OP_arithmetic.yaml`](keywords/KW_OP_arithmetic.yaml) |
| `RT707` | `MATH_DOMAIN_SQRT` | Error | Negative radicand in even root: expected x >= 0 for real numbers | [`KW_OP_arithmetic.yaml`](keywords/KW_OP_arithmetic.yaml) |
| `RT708` | `MATH_DOMAIN_TRIG` | Error | Argument out of inverse trigonometric domain: expected -1.0 <= x <= 1.0 | [`KW_OP_arithmetic.yaml`](keywords/KW_OP_arithmetic.yaml) |
| `RT709` | `MATH_POWER_UNDEFINED` | Error | Undefined power for zero base and non-positive exponent | [`KW_OP_arithmetic.yaml`](keywords/KW_OP_arithmetic.yaml) |
| `POLY001` | `POLYGLOT_TOOLCHAIN_MISSING` | Error | Required native compiler or toolchain for the requested foreign language was not found on the system | [`KW_foreign.yaml`](keywords/KW_foreign.yaml) |
| `POLY002` | `POLYGLOT_COMPILE_ERROR` | Error | Failed to compile foreign polyglot unit or C-ABI signature mismatch | [`KW_foreign.yaml`](keywords/KW_foreign.yaml) |
| `POLY003` | `FOREIGN_UNSUPPORTED_TARGET` | Error | Polyglot foreign unit is incompatible with the selected compilation target (wat-*/was-*) | [`KW_foreign.yaml`](keywords/KW_foreign.yaml) |

---

## 🔬 5. Detailed Analytical Reference for All Diagnostics

### 5.0 Family `LEX` (001–099) — Lexical Analysis and Tokenization

*Diagnostics covering literals, delimiters, indentation, and lexical tokens. Cataloged diagnostics: 8.*

#### `LEX001` — `INVALID_HASH_COMMENT`
* **Severity**: `Error`
* **Source File**: [`KW_comments.yaml`](keywords/KW_comments.yaml)
* **Trigger**: Use of '#' character without a valid qualifier ('#L', '#B', or '#D')
* **Default Message**: *"Invalid '#' character: expected '#L' for line comment, '#B...B#' for block, or '#D...D#' for docstring"*
* **Resolution Hint**: 💡 Use '#L' for single-line comments or '#B ... B#' for block comments

**Incorrect Example:**
```theflux
# wrong comment
```

**Corrected Example:**
```theflux
#L valid comment
```

---

#### `LEX002` — `UNTERMINATED_STRING`
* **Severity**: `Error`
* **Source File**: [`KW_LITERAL_string.yaml`](keywords/KW_LITERAL_string.yaml)
* **Trigger**: String literal opened with double quotes without closing quotes before end of line
* **Default Message**: *"Unterminated string literal before end of line"*
* **Resolution Hint**: 💡 Close string literal with double quotes '"' before the newline

**Incorrect Example:**
```theflux
mut as string: s = "texto sem fechar
```

**Corrected Example:**
```theflux
mut as string: s = "texto fechado"
```

---

#### `LEX003` — `TABULATION_ERROR`
* **Severity**: `Error`
* **Source File**: [`KW_comments.yaml`](keywords/KW_comments.yaml)
* **Trigger**: Use of tabulation character ('\t') in source code
* **Default Message**: *"Tabulation character '\t' is prohibited in TheFlux source code; use multiples of 3 spaces"*
* **Resolution Hint**: 💡 Replace tabulation characters '\t' with multiples of 3 spaces

**Incorrect Example:**
```theflux
program (Main) {
\tprint("hello")
}
```

**Corrected Example:**
```theflux
program (Main) {
   print("hello")
}
```

---

#### `LEX004` — `NON_ASCII_CHARACTER`
* **Severity**: `Error`
* **Source File**: [`KW_LITERAL_string.yaml`](keywords/KW_LITERAL_string.yaml)
* **Trigger**: Use of non-ASCII characters (< 0x20 or > 0x7E) outside of string literals or comments
* **Default Message**: *"Invalid non-ASCII character in source code"*
* **Resolution Hint**: 💡 Remove special characters or place Unicode text inside double-quoted string literals

**Incorrect Example:**
```theflux
mut as int64: número = 10
```

**Corrected Example:**
```theflux
mut as int64: numero = 10
```

---

#### `LEX005` — `UNTERMINATED_DOCSTRING`
* **Severity**: `Error`
* **Source File**: [`KW_comments.yaml`](keywords/KW_comments.yaml)
* **Trigger**: Docstring '#D' opened without corresponding closing delimiter 'D#' before end of file
* **Default Message**: *"Docstring opened with '#D' was not closed before end of file"*
* **Resolution Hint**: 💡 Add 'D#' at the end of the docstring to close it properly

**Incorrect Example:**
```theflux
#D
- Titulo: Example
program (Main) { }
```

**Corrected Example:**
```theflux
#D
- Titulo: Example
D#
program (Main) { }
```

---

#### `LEX006` — `UNTERMINATED_BLOCK_COMMENT`
* **Severity**: `Error`
* **Source File**: [`KW_comments.yaml`](keywords/KW_comments.yaml)
* **Trigger**: Block comment '#B' opened without corresponding closing delimiter 'B#' before end of file
* **Default Message**: *"Block comment opened with '#B' was not closed before end of file"*
* **Resolution Hint**: 💡 Add 'B#' at the end of the block comment to close it properly

**Incorrect Example:**
```theflux
#B
Unclosed comment
```

**Corrected Example:**
```theflux
#B
Closed comment
B#
```

---

#### `LEX007` — `INVALID_NUMBER_FORMAT`
* **Severity**: `Error`
* **Source File**: [`KW_LITERAL_float.yaml`](keywords/KW_LITERAL_float.yaml)
* **Trigger**: Number containing multiple decimal separators or malformed exponent notation
* **Default Message**: *"Malformed floating point literal"*
* **Resolution Hint**: 💡 Use standard format with a single decimal dot (e.g. 3.14) and valid exponent (e.g. 1.0e-3)

**Incorrect Example:**
```theflux
mut as float64: f = 3.14.15
```

**Corrected Example:**
```theflux
mut as float64: f = 3.1415
```

---

#### `LEX010` — `BOOL_INVALID_LITERAL_CASING`
* **Severity**: `Error`
* **Source File**: [`KW_LITERAL_bool.yaml`](keywords/KW_LITERAL_bool.yaml)
* **Trigger**: Boolean literal written with invalid casing (e.g., True, TRUE, False, FALSE)
* **Default Message**: *"Invalid boolean literal casing; expected strictly 'true' or 'false' in lowercase"*
* **Resolution Hint**: 💡 Write boolean literals strictly in lowercase: 'true' or 'false'

**Incorrect Example:**
```theflux
mut as bool: ativo = True
```

**Corrected Example:**
```theflux
mut as bool: ativo = true
```

---

### 5.1 Family `SYN` (100–199) — Syntax and Grammatical Structure

*Structural syntax analysis errors and grammar violations. Cataloged diagnostics: 9.*

#### `SYN100` — `UNEXPECTED_TOKEN`
* **Severity**: `Error`
* **Source File**: [`KW_program.yaml`](keywords/KW_program.yaml)
* **Trigger**: Unexpected token encountered during syntactic analysis
* **Default Message**: *"Unexpected token in declaration"*
* **Resolution Hint**: 💡 Check TheFlux grammar syntax and replace invalid tokens with canonical forms

**Incorrect Example:**
```theflux
program (Main) {
  mut as int64: x == 10
}
```

**Corrected Example:**
```theflux
program (Main) {
  mut as int64: x = 10
}
```

---

#### `SYN105` — `MUT_MISSING_AS_KEYWORD`
* **Severity**: `Error`
* **Source File**: [`KW_mut.yaml`](keywords/KW_mut.yaml)
* **Trigger**: Variable declaration with mut/imut missing the mandatory 'as' keyword before type
* **Default Message**: *"Missing 'as' keyword in typed variable declaration"*
* **Resolution Hint**: 💡 Include 'as' before the type: 'mut as <type>: <name> = <val>' or 'imut as <type>: <NAME> = <val>'

**Incorrect Example:**
```theflux
mut: x: int64 = 10
```

**Corrected Example:**
```theflux
mut as int64: x = 10
```

---

#### `SYN120` — `ROUTE_EXPECTED_DOUBLE_ARROW`
* **Severity**: `Error`
* **Source File**: [`KW_route.yaml`](keywords/KW_route.yaml)
* **Trigger**: Branch condition in route statement missing the double arrow '==>' connector
* **Default Message**: *"Expected '==>' after condition in route branch"*
* **Resolution Hint**: 💡 Add the '==>' connector between the condition and the execution block in the route branch

**Incorrect Example:**
```theflux
route {
  x > 0 { print("positivo") }
}
```

**Corrected Example:**
```theflux
route {
  x > 0 ==> { print("positivo") }
}
```

---

#### `SYN130` — `CONTRACT_OP_CANNOT_HAVE_BODY`
* **Severity**: `Error`
* **Source File**: [`KW_contract.yaml`](keywords/KW_contract.yaml)
* **Trigger**: Operation inside 'contract' declared with execution body '==> { ... }'
* **Default Message**: *"Operations within 'contract' define signatures only and cannot have execution bodies"*
* **Resolution Hint**: 💡 Remove the operation body ('==> { ... }'); implementations belong exclusively to 'agent'

**Incorrect Example:**
```theflux
contract (Servico) {
  op somar(as int64: a) as int64 ==> { emit(nice, a + 1, "ok") }
}
```

**Corrected Example:**
```theflux
contract (Servico) {
  op somar(as int64: a) as int64
}
```

---

#### `SYN140` — `UNCLOSED_DELIMITER`
* **Severity**: `Error`
* **Source File**: [`KW_program.yaml`](keywords/KW_program.yaml)
* **Trigger**: Unbalanced delimiters: parentheses, brackets, or curly braces not matching
* **Default Message**: *"Unbalanced delimiter: expected matching closing delimiter"*
* **Resolution Hint**: 💡 Ensure all '(', '[', and '{' have corresponding ')', ']', and '}' in the correct scope

**Incorrect Example:**
```theflux
program (Main {
  print("ola")
}
```

**Corrected Example:**
```theflux
program (Main) {
  print("ola")
}
```

---

#### `SYN150` — `TENSOR_REQUIRES_SHAPE`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_tensor.yaml`](keywords/KW_TYPE_tensor.yaml)
* **Trigger**: Tensor declaration without canonical shape dimensions syntax 'tensor[dim1, dim2, ...]' or missing 'of <type>'
* **Default Message**: *"Tensor requires dimension shape and element type: 'tensor[D1, D2, ...] of <type>'"*
* **Resolution Hint**: 💡 Declare dimensions in brackets and element type with 'of': 'mut as tensor[3, 3] of float64: m'

**Incorrect Example:**
```theflux
mut as tensor of float64: t = [1.0, 2.0]
```

**Corrected Example:**
```theflux
mut as tensor[2] of float64: t = [1.0, 2.0]
```

---

#### `SYN151` — `TENSOR_REQUIRES_OF_TYPE`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_tensor.yaml`](keywords/KW_TYPE_tensor.yaml)
* **Trigger**: Tensor literal elements count does not match the dimensions declared in the tensor shape
* **Default Message**: *"Tensor literal dimensions do not match the declared tensor shape"*
* **Resolution Hint**: 💡 Verify the number of elements in each row and column to match the declared shape

**Incorrect Example:**
```theflux
mut as tensor[3]: t = [1.0, 2.0, 3.0]
```

**Corrected Example:**
```theflux
mut as tensor[3] of float64: t = [1.0, 2.0, 3.0]
```

---

#### `SYN160` — `LIST_REQUIRES_OF_TYPE`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_list.yaml`](keywords/KW_TYPE_list.yaml)
* **Trigger**: List declaration without 'of <type>' specifying element type
* **Default Message**: *"List declaration requires element type: 'list of <type>'"*
* **Resolution Hint**: 💡 Specify element type with 'of': 'mut as list of int64: my_list'

**Incorrect Example:**
```theflux
mut as list: xs = [1, 2, 3]
```

**Corrected Example:**
```theflux
mut as list of int64: xs = [1, 2, 3]
```

---

#### `SYN161` — `SET_REQUIRES_OF_TYPE`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_set.yaml`](keywords/KW_TYPE_set.yaml)
* **Trigger**: Set declaration without 'of <type>' specifying element type
* **Default Message**: *"Set declaration requires element type: 'set of <type>'"*
* **Resolution Hint**: 💡 Specify element type with 'of': 'mut as set of string: my_set'

**Incorrect Example:**
```theflux
mut as set: s = {"a", "b"}
```

**Corrected Example:**
```theflux
mut as set of string: s = {"a", "b"}
```

---

### 5.2 Family `IMP` (200–299) — Modules and Import Resolution

*Module loading, visibility, and `use` resolution errors. Cataloged diagnostics: 4.*

#### `IMP201` — `MODULE_NOT_FOUND`
* **Severity**: `Error`
* **Source File**: [`KW_use.yaml`](keywords/KW_use.yaml)
* **Trigger**: Import directive 'use' referencing a module or .fdsl file that does not exist on disk
* **Default Message**: *"Imported module or file not found on disk"*
* **Resolution Hint**: 💡 Verify module spelling and ensure the .fdsl file exists in stdlib/ or import search path

**Incorrect Example:**
```theflux
use ModuloInexistente as MI
```

**Corrected Example:**
```theflux
use MathStdLib as MS
```

---

#### `IMP202` — `CIRCULAR_IMPORT`
* **Severity**: `Error`
* **Source File**: [`KW_use.yaml`](keywords/KW_use.yaml)
* **Trigger**: Circular dependency detected between imported modules
* **Default Message**: *"Circular dependency detected among imported modules"*
* **Resolution Hint**: 💡 Refactor modules to break dependency cycle, extracting shared types or contracts into a common aggregator

**Incorrect Example:**
```theflux
# ModuloA importa ModuloB e ModuloB importa ModuloA
use ModuloB
```

**Corrected Example:**
```theflux
use ModuloComum
```

---

#### `IMP203` — `PRIVATE_OP_ACCESS`
* **Severity**: `Error`
* **Source File**: [`KW_use.yaml`](keywords/KW_use.yaml)
* **Trigger**: Attempt to call private operation (prefixed with '_') from outside its defining module
* **Default Message**: *"Cannot access private operation; operations prefixed with '_' are private to their module"*
* **Resolution Hint**: 💡 Use public contract operations instead of calling internal private helpers ('op _*') directly

**Incorrect Example:**
```theflux
use CalculadoraAgent::_auxiliar as aux
```

**Corrected Example:**
```theflux
use CalculadoraAgent::somar as somar
```

---

#### `IMP204` — `DUPLICATE_IMPORT_ALIAS`
* **Severity**: `Error`
* **Source File**: [`KW_use.yaml`](keywords/KW_use.yaml)
* **Trigger**: Multiple modules imported with conflicting aliases or identifiers in the same scope
* **Default Message**: *"Import alias conflict: identifier already in use by another module"*
* **Resolution Hint**: 💡 Provide a distinct alias with 'as': 'use ModuleA as MA' and 'use ModuleB as MB'

**Incorrect Example:**
```theflux
use ModuloA as M
use ModuloB as M
```

**Corrected Example:**
```theflux
use ModuloA as MA
use ModuloB as MB
```

---

### 5.3 Family `SEM` (016–019, 300–399) — Semantic Analysis, FFI, and Target Guards

*Semantic rules covering scope, conventions, `unsafe` boundaries, and target guards. Cataloged diagnostics: 28.*

#### `SEM016` — `FREESTANDING_FORBIDDEN_FEATURE`
* **Severity**: `Error`
* **Source File**: [`KW_program.yaml`](keywords/KW_program.yaml)
* **Trigger**: Use of standard-runtime-dependent construct in reserved freestanding / static-library mode (TheFlux.ebnf v1.2+)
* **Default Message**: *"Feature not allowed in freestanding / runtime-free static library mode"*
* **Resolution Hint**: 💡 Restrict freestanding code to scalar types, rawptr, and direct OS/FFI calls, or build with standard runtime

**Incorrect Example:**
```theflux
# In reserved freestanding mode (without libfluxrt):
program (Main) {
   mut as list of int64: xs = [1, 2, 3]
}
```

**Corrected Example:**
```theflux
export "C" op somaFreestanding (as int64: a, as int64: b) as int64 ==> {
   mut as int64: r = a + b
   emit(nice, r, "ok")
}
```

---

#### `SEM017` — `UNSAFE_REQUIRED`
* **Severity**: `Error`
* **Source File**: [`KW_unsafe.yaml`](keywords/KW_unsafe.yaml)
* **Trigger**: Invocation of rawptr memory, atomic, TLS, CPU intrinsic, dylib, extern symbol, `inline "asm"`, or `inline "<lang>"` outside an `unsafe { ... }` block
* **Default Message**: *"Low-level memory, atomic, or FFI/ASM operation requires an explicit 'unsafe { ... }' block"*
* **Resolution Hint**: 💡 Wrap the sensitive call or inline expression in 'unsafe { ... }' and ensure valid pointers and bounds

**Incorrect Example:**
```theflux
use LowLevelStdLib as Low

program (Main) {
   mut as rawptr: ptr = lowRawAlloc(16)
}
```

**Corrected Example:**
```theflux
use LowLevelStdLib as Low

program (Main) {
   unsafe {
      mut as rawptr: ptr = lowRawAlloc(16)
      lowRawFree(ptr)
   }
}
```

---

#### `SEM018` — `WASM_UNSUPPORTED_HW_OP`
* **Severity**: `Error`
* **Source File**: [`KW_inline.yaml`](keywords/KW_inline.yaml)
* **Trigger**: Use of physical CPU instructions (`inline "asm"`, `lowCpuCpuid`, `lowCpuXgetbv`, `lowCpuRdtsc`, `lowCpuArm64*`, `lowCpuRiscv*`) on a target without direct host hardware access (e.g. WebAssembly `wat-*`/`was-*`, or `in`/`vm`/`vmr` for `inline "asm"`)
* **Default Message**: *"Physical CPU instructions or `inline "asm"` are not supported on this compilation target (e.g., WebAssembly Sandbox)"*
* **Resolution Hint**: 💡 Compile with '--target llvm' for `inline "asm"`, or use '--target llvm', '--target in', or '--target vm'/'vmr' for supported host hardware intrinsics

**Incorrect Example:**
```theflux
program (Main) {
   unsafe {
      mut as int64: x = inline "asm" ( "rdtsc" : "=A" ) as int64
   }
}
# Compiled with --target was-1.0 -> [SEM018 - WASM_UNSUPPORTED_HW_OP]
```

**Corrected Example:**
```theflux
# Compile with '--target llvm' on x86_64 host:
program (Main) {
   unsafe {
      mut as int64: a = 10
      mut as int64: b = 32
      mut as int64: s = inline "asm" ( "lea ($1, $2), $0" : "=r" : "r"(a), "r"(b) : "memory" ) as int64
      print(s)
   }
}
```

---

#### `SEM019` — `WASM_UNSUPPORTED_HOST_ABI`
* **Severity**: `Error`
* **Source File**: [`KW_extern.yaml`](keywords/KW_extern.yaml)
* **Trigger**: Use of host-native `extern` contracts, dynamic library calls (`lowDylib*`), or host OS FFI (`win32`/`posix`/`libc`) when targeting WebAssembly (`wat-*`/`was-*`)
* **Default Message**: *"Host OS native APIs and ABI contracts are not supported on WebAssembly targets (wat-*/was-*)"*
* **Resolution Hint**: 💡 Target '--target llvm', '--target in', or '--target vm'/'vmr' when using native extern contracts, dylibs, or host OS APIs

**Incorrect Example:**
```theflux
extern "C" from "libc" contract (HostC) {
   op hostPid = "getpid" () as int32
}
# Compiled with --target was-1.0 -> [SEM019 - WASM_UNSUPPORTED_HOST_ABI]
```

**Corrected Example:**
```theflux
# Run on native/host targets (--target llvm / in / vmr):
extern "C" from "libc" contract (HostC) {
   op hostPid = "getpid" () as int32
}
program (Main) {
   unsafe {
      mut as int32: pid = hostPid()
      print(pid)
   }
}
```

---

#### `SEM301` — `INT_LITERAL_OUT_OF_RANGE`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_int.yaml`](keywords/KW_TYPE_int.yaml)
* **Trigger**: Integer literal outside range supported by declared type
* **Default Message**: *"Integer literal value out of range for the specified integer type"*
* **Resolution Hint**: 💡 Use a wider integer type (e.g. int64) or adjust the literal within type limits

**Incorrect Example:**
```theflux
mut as int8: x = 300
```

**Corrected Example:**
```theflux
mut as int16: x = 300
```

---

#### `SEM303` — `UNDEFINED_IDENTIFIER`
* **Severity**: `Error`
* **Source File**: [`KW_mut.yaml`](keywords/KW_mut.yaml)
* **Trigger**: Assignment to variable that was not previously declared with 'mut' or 'imut'
* **Default Message**: *"Undefined identifier; variable must be declared before assignment"*
* **Resolution Hint**: 💡 Declare variable with 'mut as <type>: <name> = <val>' before reassigning it

**Incorrect Example:**
```theflux
x = 10
```

**Corrected Example:**
```theflux
mut as int64: x = 10
```

---

#### `SEM304` — `DUPLICATE_IDENTIFIER`
* **Severity**: `Error`
* **Source File**: [`KW_mut.yaml`](keywords/KW_mut.yaml)
* **Trigger**: Attempt to redeclare existing identifier in the same scope
* **Default Message**: *"Identifier already declared in the current scope"*
* **Resolution Hint**: 💡 Use a distinct variable name or reassign existing mutable variable without redeclaring it

**Incorrect Example:**
```theflux
mut as int64: total = 1
mut as int64: total = 2
```

**Corrected Example:**
```theflux
mut as int64: total_inicial = 1
mut as int64: total_final = 2
```

---

#### `SEM305` — `IMMUT_REQUIRES_INITIALIZER`
* **Severity**: `Error`
* **Source File**: [`KW_imut.yaml`](keywords/KW_imut.yaml)
* **Trigger**: Immutable identifier ('imut') declared without initial value
* **Default Message**: *"Immutable variable requires mandatory initial value during declaration"*
* **Resolution Hint**: 💡 Provide an initializer expression: 'imut as <type>: NAME = <value>'

**Incorrect Example:**
```theflux
imut as int64: LIMITE
```

**Corrected Example:**
```theflux
imut as int64: LIMITE = 100
```

---

#### `SEM306` — `MUT_IDENTIFIER_SNAKE_CASE`
* **Severity**: `Warning`
* **Source File**: [`KW_mut.yaml`](keywords/KW_mut.yaml)
* **Trigger**: Mutable variable ('mut') identifier not in snake_case
* **Default Message**: *"Mutable variable name must strictly follow snake_case convention"*
* **Resolution Hint**: 💡 Rename mutable identifier using lowercase letters and underscores: 'minha_variavel'

**Incorrect Example:**
```theflux
mut as int64: contadorTotal = 0
```

**Corrected Example:**
```theflux
mut as int64: contador_total = 0
```

---

#### `SEM307` — `IMMUT_IDENTIFIER_SCREAMING_SNAKE`
* **Severity**: `Warning`
* **Source File**: [`KW_imut.yaml`](keywords/KW_imut.yaml)
* **Trigger**: Immutable identifier ('imut') not in SCREAMING_SNAKE_CASE
* **Default Message**: *"Immutable variable name must strictly follow SCREAMING_SNAKE_CASE convention"*
* **Resolution Hint**: 💡 Rename immutable identifier using uppercase letters and underscores: 'VALOR_CONSTANTE'

**Incorrect Example:**
```theflux
imut as int64: maxValor = 50
```

**Corrected Example:**
```theflux
imut as int64: MAX_VALOR = 50
```

---

#### `SEM310` — `PROGRAM_NAME_PASCAL_CASE`
* **Severity**: `Error`
* **Source File**: [`KW_program.yaml`](keywords/KW_program.yaml)
* **Trigger**: Execution of code or statements outside of any function, agent operation, or program block
* **Default Message**: *"Statements not allowed at root file level; code must reside inside 'program', 'function', or 'agent'"*
* **Resolution Hint**: 💡 Wrap executable statements inside 'program (Name) { ... }'

**Incorrect Example:**
```theflux
program (meuPrograma) { }
```

**Corrected Example:**
```theflux
program (MeuPrograma) { }
```

---

#### `SEM311` — `PROGRAM_PROHIBITED_IN_FDSL`
* **Severity**: `Error`
* **Source File**: [`KW_program.yaml`](keywords/KW_program.yaml)
* **Trigger**: More than one 'program' block declared in the same .flux file
* **Default Message**: *"Multiple 'program' blocks in the same file; only one entry point is allowed per file"*
* **Resolution Hint**: 💡 Consolidate logic into a single 'program (Name) { ... }' entry point

**Incorrect Example:**
```theflux
# Em MinhaLib.fdsl
program (Main) { }
```

**Corrected Example:**
```theflux
# Em MinhaLib.fdsl
agent (MinhaLib) { }
```

---

#### `SEM312` — `PROGRAM_MISSING_IN_FLUX`
* **Severity**: `Error`
* **Source File**: [`KW_program.yaml`](keywords/KW_program.yaml)
* **Trigger**: Program block identifier not matching filename or not in PascalCase
* **Default Message**: *"Program name must follow PascalCase and match file stem"*
* **Resolution Hint**: 💡 Ensure program name is in PascalCase: 'program (ExampleProgram)'

**Incorrect Example:**
```theflux
# Arquivo sem bloco program
print("ola")
```

**Corrected Example:**
```theflux
program (Main) {
  print("ola")
}
```

---

#### `SEM320` — `ROUTE_WILDCARD_NOT_LAST`
* **Severity**: `Error`
* **Source File**: [`KW_route.yaml`](keywords/KW_route.yaml)
* **Trigger**: Wildcard pattern '_' in route statement positioned before other specific condition branches
* **Default Message**: *"Wildcard branch '_' must be the last branch in a route statement"*
* **Resolution Hint**: 💡 Move the wildcard fallback branch '_ ==> { ... }' to the very end of the route block

**Incorrect Example:**
```theflux
route {
  _ ==> { print("fallback") }
  x == 1 ==> { print("um") }
}
```

**Corrected Example:**
```theflux
route {
  x == 1 ==> { print("um") }
  _ ==> { print("fallback") }
}
```

---

#### `SEM330` — `CONTRACT_NAME_PASCAL_CASE`
* **Severity**: `Error`
* **Source File**: [`KW_contract.yaml`](keywords/KW_contract.yaml)
* **Trigger**: Contract identifier not in PascalCase
* **Default Message**: *"Contract name must strictly follow PascalCase convention"*
* **Resolution Hint**: 💡 Rename contract using PascalCase: 'contract (MyContract)'

**Incorrect Example:**
```theflux
contract (meuContrato) {
  op executar() as int64
}
```

**Corrected Example:**
```theflux
contract (MeuContrato) {
  op executar() as int64
}
```

---

#### `SEM331` — `CONTRACT_OP_CAMEL_CASE`
* **Severity**: `Error`
* **Source File**: [`KW_contract.yaml`](keywords/KW_contract.yaml)
* **Trigger**: Operation identifier inside contract not in camelCase
* **Default Message**: *"Contract operation name must strictly follow camelCase convention"*
* **Resolution Hint**: 💡 Rename operation using camelCase: 'op calculateTotal'

**Incorrect Example:**
```theflux
contract (Processador) {
  op ExecutarTarefa() as bool
}
```

**Corrected Example:**
```theflux
contract (Processador) {
  op executarTarefa() as bool
}
```

---

#### `SEM340` — `AGENT_MISSING_CONTRACT_OP`
* **Severity**: `Error`
* **Source File**: [`KW_agent.yaml`](keywords/KW_agent.yaml)
* **Trigger**: Agent implements contract without defining all operations specified by that contract
* **Default Message**: *"Agent missing contract operation implementation"*
* **Resolution Hint**: 💡 Implement all operations specified in the contract inside the agent block

**Incorrect Example:**
```theflux
contract (Calculadora) { op somar(as int64: a) as int64 }
agent (MeuAgente) impl Calculadora { }
```

**Corrected Example:**
```theflux
contract (Calculadora) { op somar(as int64: a) as int64 }
agent (MeuAgente) impl Calculadora {
  op somar(as int64: a) as int64 ==> { emit(nice, a, "ok") }
}
```

---

#### `SEM341` — `AGENT_NAME_PASCAL_CASE`
* **Severity**: `Error`
* **Source File**: [`KW_agent.yaml`](keywords/KW_agent.yaml)
* **Trigger**: Agent identifier not in PascalCase
* **Default Message**: *"Agent name must strictly follow PascalCase convention"*
* **Resolution Hint**: 💡 Rename agent using PascalCase: 'agent (MyAgent)'

**Incorrect Example:**
```theflux
agent (meuAgente) { }
```

**Corrected Example:**
```theflux
agent (MeuAgente) { }
```

---

#### `SEM342` — `AGENT_PROHIBITED_IN_FLUX_FILE`
* **Severity**: `Error`
* **Source File**: [`KW_agent.yaml`](keywords/KW_agent.yaml)
* **Trigger**: Agent declared inside executable .flux file instead of modular .fdsl file
* **Default Message**: *"Agent declarations are prohibited in .flux files; agents must reside in .fdsl modules"*
* **Resolution Hint**: 💡 Move agent definition to a dedicated .fdsl file and import it with 'use'

**Incorrect Example:**
```theflux
# Em main.flux
agent (MeuAgente) { }
```

**Corrected Example:**
```theflux
# Em modulo.fdsl: agent (MeuAgente) { ... }
# Em main.flux: use MeuAgente
```

---

#### `SEM350` — `EMIT_INVALID_CHANNEL`
* **Severity**: `Error`
* **Source File**: [`KW_emit.yaml`](keywords/KW_emit.yaml)
* **Trigger**: Emit instruction using channel other than 'nice' or 'fail'
* **Default Message**: *"Invalid emit channel; expected 'nice' for success or 'fail' for failure"*
* **Resolution Hint**: 💡 Use canonical channel: 'emit(nice, value, "ok")' or 'emit(fail, value, "error message")'

**Incorrect Example:**
```theflux
emit(ok, resultado, "sucesso")
```

**Corrected Example:**
```theflux
emit(nice, resultado, "sucesso")
```

---

#### `SEM351` — `EMIT_NON_TERMINAL_STATEMENT`
* **Severity**: `Error`
* **Source File**: [`KW_emit.yaml`](keywords/KW_emit.yaml)
* **Trigger**: Statements placed after terminal emit instruction within the same block
* **Default Message**: *"Unreachable code: emit is terminal and exits the current operation/function"*
* **Resolution Hint**: 💡 Remove statements following 'emit' or place them before the emit call

**Incorrect Example:**
```theflux
emit(nice, total, "fim")
print("depois do emit")
```

**Corrected Example:**
```theflux
print("antes do emit")
emit(nice, total, "fim")
```

---

#### `SEM360` — `STRUCT_NAME_PASCAL_CASE`
* **Severity**: `Error`
* **Source File**: [`KW_struct.yaml`](keywords/KW_struct.yaml)
* **Trigger**: Struct identifier not in PascalCase
* **Default Message**: *"Struct name must strictly follow PascalCase convention"*
* **Resolution Hint**: 💡 Rename struct using PascalCase: 'struct (MyStruct)'

**Incorrect Example:**
```theflux
struct (usuario) {
  mut: .nome: string
}
```

**Corrected Example:**
```theflux
struct (Usuario) {
  mut: .nome: string
}
```

---

#### `SEM361` — `STRUCT_UNKNOWN_FIELD`
* **Severity**: `Error`
* **Source File**: [`KW_struct.yaml`](keywords/KW_struct.yaml)
* **Trigger**: Field access on struct with name not declared in struct definition
* **Default Message**: *"Unknown struct field: field not declared in struct schema"*
* **Resolution Hint**: 💡 Verify struct schema and check field spelling

**Incorrect Example:**
```theflux
print(evento.naame)
```

**Corrected Example:**
```theflux
print(evento.nome)
```

---

#### `SEM362` — `STRUCT_MUTABLE_FIELD_SNAKE_CASE`
* **Severity**: `Warning`
* **Source File**: [`KW_struct.yaml`](keywords/KW_struct.yaml)
* **Trigger**: Mutable field in struct not in snake_case
* **Default Message**: *"Mutable struct field name must strictly follow snake_case convention"*
* **Resolution Hint**: 💡 Rename mutable field using snake_case: 'mut as int64: my_field'

**Incorrect Example:**
```theflux
struct (Config) {
  mut: .meuCampo: int64
}
```

**Corrected Example:**
```theflux
struct (Config) {
  mut: .meu_campo: int64
}
```

---

#### `SEM363` — `STRUCT_IMMUTABLE_FIELD_SCREAMING_SNAKE`
* **Severity**: `Warning`
* **Source File**: [`KW_struct.yaml`](keywords/KW_struct.yaml)
* **Trigger**: Immutable field in struct not in SCREAMING_SNAKE_CASE
* **Default Message**: *"Immutable struct field name must strictly follow SCREAMING_SNAKE_CASE convention"*
* **Resolution Hint**: 💡 Rename immutable field using SCREAMING_SNAKE_CASE: 'imut as int64: MY_FIELD'

**Incorrect Example:**
```theflux
struct (Config) {
  imut: .idUnico: int64
}
```

**Corrected Example:**
```theflux
struct (Config) {
  imut: .ID_UNICO: int64
}
```

---

#### `SEM370` — `ENUM_NAME_PASCAL_CASE`
* **Severity**: `Error`
* **Source File**: [`KW_enum.yaml`](keywords/KW_enum.yaml)
* **Trigger**: Enum identifier not in PascalCase
* **Default Message**: *"Enum name must strictly follow PascalCase convention"*
* **Resolution Hint**: 💡 Rename enum using PascalCase: 'enum (MyEnum)'

**Incorrect Example:**
```theflux
enum (status) {
  Ativo
}
```

**Corrected Example:**
```theflux
enum (Status) {
  Ativo
}
```

---

#### `SEM371` — `ENUM_UNKNOWN_VARIANT`
* **Severity**: `Error`
* **Source File**: [`KW_enum.yaml`](keywords/KW_enum.yaml)
* **Trigger**: Pattern matching or instantiation of enum with variant name not declared in enum definition
* **Default Message**: *"Unknown enum variant: variant not declared in enum schema"*
* **Resolution Hint**: 💡 Check enum definition and match declared variant names

**Incorrect Example:**
```theflux
mut as Status: s = Status::Pendente
```

**Corrected Example:**
```theflux
mut as Status: s = Status::Aberto
```

---

#### `SEM372` — `ENUM_VARIANT_PASCAL_CASE`
* **Severity**: `Error`
* **Source File**: [`KW_enum.yaml`](keywords/KW_enum.yaml)
* **Trigger**: Enum variant name not in PascalCase
* **Default Message**: *"Enum variant name must strictly follow PascalCase convention"*
* **Resolution Hint**: 💡 Rename enum variant using PascalCase: 'VariantName'

**Incorrect Example:**
```theflux
enum (Status) {
  ativo
}
```

**Corrected Example:**
```theflux
enum (Status) {
  Ativo
}
```

---

### 5.4 Family `TYP` (400–499) — Type System and Static Typing

*Static type incompatibilities across primitives, structs, and operation outputs. Cataloged diagnostics: 20.*

#### `TYP401` — `EXPECT_INT_GOT_FLOAT`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_int.yaml`](keywords/KW_TYPE_int.yaml)
* **Trigger**: Variable or parameter of type integer receives a floating point value (float)
* **Default Message**: *"Expected integer (int), got float"*
* **Resolution Hint**: 💡 Convert float to integer with 'as int64' or declare variable as float64

**Incorrect Example:**
```theflux
mut as int64: x = 3.14
```

**Corrected Example:**
```theflux
mut as int64: x = trunc(3.14)
```

---

#### `TYP402` — `EXPECT_INT_GOT_COMPLEX`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_int.yaml`](keywords/KW_TYPE_int.yaml)
* **Trigger**: Variable or parameter of type integer receives a complex number
* **Default Message**: *"Expected integer (int), got complex"*
* **Resolution Hint**: 💡 Extract real part with '.real' and convert with 'as int64'

**Incorrect Example:**
```theflux
mut as int64: x = 1 + 2i
```

**Corrected Example:**
```theflux
mut as int64: x = trunc((1 + 2i).real)
```

---

#### `TYP403` — `EXPECT_INT_GOT_STRING`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_int.yaml`](keywords/KW_TYPE_int.yaml)
* **Trigger**: Variable or parameter of type integer receives a string text
* **Default Message**: *"Expected integer (int), got string"*
* **Resolution Hint**: 💡 Parse string to integer using ConvertStdLib::stringToInt64()

**Incorrect Example:**
```theflux
mut as int64: x = "42"
```

**Corrected Example:**
```theflux
mut as int64: x = parse_int("42")
```

---

#### `TYP404` — `EXPECT_INT_GOT_BOOL`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_int.yaml`](keywords/KW_TYPE_int.yaml)
* **Trigger**: Variable or parameter of type integer receives a boolean
* **Default Message**: *"Expected integer (int), got bool"*
* **Resolution Hint**: 💡 Use conditional check: 'route { b ==> 1; _ ==> 0 }'

**Incorrect Example:**
```theflux
mut as int64: x = true
```

**Corrected Example:**
```theflux
mut as int64: x = true as int64
```

---

#### `TYP411` — `EXPECT_COMPLEX_GOT_INT`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_complex.yaml`](keywords/KW_TYPE_complex.yaml)
* **Trigger**: Variable or parameter of type complex receives an integer
* **Default Message**: *"Expected complex, got integer (int)"*
* **Resolution Hint**: 💡 Construct complex number: '10 + 0i' or use complex constructor

**Incorrect Example:**
```theflux
mut as complex128: c = 42
```

**Corrected Example:**
```theflux
mut as complex128: c = 42 + 0i
```

---

#### `TYP412` — `EXPECT_COMPLEX_GOT_FLOAT`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_complex.yaml`](keywords/KW_TYPE_complex.yaml)
* **Trigger**: Variable or parameter of type complex receives a float
* **Default Message**: *"Expected complex, got float"*
* **Resolution Hint**: 💡 Construct complex number with zero imaginary part: '3.14 + 0i'

**Incorrect Example:**
```theflux
mut as complex128: c = 3.14
```

**Corrected Example:**
```theflux
mut as complex128: c = 3.14 + 0.0i
```

---

#### `TYP413` — `EXPECT_COMPLEX_GOT_STRING`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_complex.yaml`](keywords/KW_TYPE_complex.yaml)
* **Trigger**: Variable or parameter of type complex receives a string text
* **Default Message**: *"Expected complex, got string"*
* **Resolution Hint**: 💡 Parse string to complex using ConvertStdLib parser

**Incorrect Example:**
```theflux
mut as complex128: c = "1+2i"
```

**Corrected Example:**
```theflux
mut as complex128: c = parse_complex("1+2i")
```

---

#### `TYP414` — `EXPECT_COMPLEX_GOT_BOOL`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_complex.yaml`](keywords/KW_TYPE_complex.yaml)
* **Trigger**: Variable or parameter of type complex receives a boolean
* **Default Message**: *"Expected complex, got bool"*
* **Resolution Hint**: 💡 Use explicit route branch to produce complex value

**Incorrect Example:**
```theflux
mut as complex128: c = true
```

**Corrected Example:**
```theflux
mut as complex128: c = (true as int64) + 0i
```

---

#### `TYP421` — `EXPECT_FLOAT_GOT_COMPLEX`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_float.yaml`](keywords/KW_TYPE_float.yaml)
* **Trigger**: Variable or parameter of type float receives a complex number
* **Default Message**: *"Expected float, got complex"*
* **Resolution Hint**: 💡 Extract real part with '.real' or magnitude with 'abs()'

**Incorrect Example:**
```theflux
mut as float64: f = 1.5 + 2.0i
```

**Corrected Example:**
```theflux
mut as float64: f = (1.5 + 2.0i).real
```

---

#### `TYP422` — `EXPECT_FLOAT_GOT_STRING`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_float.yaml`](keywords/KW_TYPE_float.yaml)
* **Trigger**: Variable or parameter of type float receives a string text
* **Default Message**: *"Expected float, got string"*
* **Resolution Hint**: 💡 Parse string to float using ConvertStdLib::stringToFloat64()

**Incorrect Example:**
```theflux
mut as float64: f = "3.14159"
```

**Corrected Example:**
```theflux
mut as float64: f = parse_float("3.14159")
```

---

#### `TYP423` — `EXPECT_FLOAT_GOT_BOOL`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_float.yaml`](keywords/KW_TYPE_float.yaml)
* **Trigger**: Variable or parameter of type float receives a boolean
* **Default Message**: *"Expected float, got bool"*
* **Resolution Hint**: 💡 Use conditional check: 'route { b ==> 1.0; _ ==> 0.0 }'

**Incorrect Example:**
```theflux
mut as float64: f = true
```

**Corrected Example:**
```theflux
mut as float64: f = 1.0
```

---

#### `TYP431` — `EXPECT_STRING_GOT_INT`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_string.yaml`](keywords/KW_TYPE_string.yaml)
* **Trigger**: Variable or parameter of type string receives an integer
* **Default Message**: *"Expected string, got integer (int)"*
* **Resolution Hint**: 💡 Convert integer to string with ConvertStdLib::int64ToString() or string interpolation

**Incorrect Example:**
```theflux
mut as string: s = 42
```

**Corrected Example:**
```theflux
mut as string: s = "$(42)"
```

---

#### `TYP432` — `EXPECT_STRING_GOT_FLOAT`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_string.yaml`](keywords/KW_TYPE_string.yaml)
* **Trigger**: Variable or parameter of type string receives a float
* **Default Message**: *"Expected string, got float"*
* **Resolution Hint**: 💡 Convert float to string with ConvertStdLib::float64ToString()

**Incorrect Example:**
```theflux
mut as string: s = 3.14
```

**Corrected Example:**
```theflux
mut as string: s = "$(3.14)"
```

---

#### `TYP433` — `EXPECT_STRING_GOT_COMPLEX`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_string.yaml`](keywords/KW_TYPE_string.yaml)
* **Trigger**: Variable or parameter of type string receives a complex number
* **Default Message**: *"Expected string, got complex"*
* **Resolution Hint**: 💡 Convert complex to string formatting real and imaginary parts

**Incorrect Example:**
```theflux
mut as string: s = 1 + 2i
```

**Corrected Example:**
```theflux
mut as string: s = "$(1 + 2i)"
```

---

#### `TYP434` — `EXPECT_STRING_GOT_BOOL`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_string.yaml`](keywords/KW_TYPE_string.yaml)
* **Trigger**: Variable or parameter of type string receives a boolean
* **Default Message**: *"Expected string, got bool"*
* **Resolution Hint**: 💡 Convert boolean to string: 'route { b ==> "true"; _ ==> "false" }'

**Incorrect Example:**
```theflux
mut as string: s = true
```

**Corrected Example:**
```theflux
mut as string: s = "$(true)"
```

---

#### `TYP441` — `EXPECT_BOOL_GOT_INT`
* **Severity**: `Error`
* **Source File**: [`KW_LITERAL_bool.yaml`](keywords/KW_LITERAL_bool.yaml)
* **Trigger**: Expression expects a boolean (bool) and received an integer
* **Default Message**: *"Expected bool, got integer (int)"*
* **Resolution Hint**: 💡 Use boolean comparison (e.g. 'val != 0') instead of bare integer

**Incorrect Example:**
```theflux
mut as bool: b = 1
```

**Corrected Example:**
```theflux
mut as bool: b = (1 != 0)
```

---

#### `TYP442` — `EXPECT_BOOL_GOT_STRING`
* **Severity**: `Error`
* **Source File**: [`KW_LITERAL_bool.yaml`](keywords/KW_LITERAL_bool.yaml)
* **Trigger**: Expression expects a boolean (bool) and received a string
* **Default Message**: *"Expected bool, got string"*
* **Resolution Hint**: 💡 Compare string content (e.g. 's == "true"')

**Incorrect Example:**
```theflux
mut as bool: b = "true"
```

**Corrected Example:**
```theflux
mut as bool: b = ("true" == "true")
```

---

#### `TYP443` — `EXPECT_BOOL_GOT_FLOAT`
* **Severity**: `Error`
* **Source File**: [`KW_LITERAL_bool.yaml`](keywords/KW_LITERAL_bool.yaml)
* **Trigger**: Expression expects a boolean (bool) and received a float
* **Default Message**: *"Expected bool, got float"*
* **Resolution Hint**: 💡 Use comparison (e.g. 'f != 0.0')

**Incorrect Example:**
```theflux
mut as bool: b = 0.0
```

**Corrected Example:**
```theflux
mut as bool: b = (0.0 != 0.0)
```

---

#### `TYP450` — `EMIT_RETURN_TYPE_MISMATCH`
* **Severity**: `Error`
* **Source File**: [`KW_emit.yaml`](keywords/KW_emit.yaml)
* **Trigger**: Value type emitted in emit does not match declared return type in operation signature
* **Default Message**: *"Emitted value type does not match operation declared return type"*
* **Resolution Hint**: 💡 Ensure the second argument in 'emit(channel, value, msg)' matches the operation return type

**Incorrect Example:**
```theflux
op calcular() as int64 ==> {
  mut as string: txt = "42"
  emit(nice, txt, "ok")
}
```

**Corrected Example:**
```theflux
op calcular() as int64 ==> {
  mut as int64: num = 42
  emit(nice, num, "ok")
}
```

---

#### `TYP499` — `TYPE_MISMATCH_GENERIC`
* **Severity**: `Error`
* **Source File**: [`KW_program.yaml`](keywords/KW_program.yaml)
* **Trigger**: Type incompatibility: expected and actual types are not compatible
* **Default Message**: *"Generic type mismatch: types are incompatible"*
* **Resolution Hint**: 💡 Verify types of expressions and convert values explicitly with 'as <type>'

**Incorrect Example:**
```theflux
mut as int64: x = (1 > 0)
```

**Corrected Example:**
```theflux
mut as int64: x = 1
```

---

### 5.5 Family `OWN` (500–599) — Memory Ownership and Mutability

*Ownership, borrowing, and immutability constraint violations. Cataloged diagnostics: 5.*

#### `OWN501` — `CANNOT_MUTATE_IMMUTABLE`
* **Severity**: `Error`
* **Source File**: [`KW_imut.yaml`](keywords/KW_imut.yaml)
* **Trigger**: Attempt to reassign or mutate value of immutable identifier ('imut')
* **Default Message**: *"Cannot mutate immutable variable; variable declared with 'imut' is read-only"*
* **Resolution Hint**: 💡 Declare variable as mutable with 'mut' instead of 'imut' if reassignments are needed

**Incorrect Example:**
```theflux
imut as int64: TOTAL = 10
TOTAL = 20
```

**Corrected Example:**
```theflux
mut as int64: total = 10
total = 20
```

---

#### `OWN502` — `CANNOT_MUTATE_IMMUT_FIELD`
* **Severity**: `Error`
* **Source File**: [`KW_imut.yaml`](keywords/KW_imut.yaml)
* **Trigger**: Attempt to reassign immutable field of a struct
* **Default Message**: *"Struct field is immutable and cannot be reassigned"*
* **Resolution Hint**: 💡 Declare struct field with 'mut' instead of 'imut' in struct schema

**Incorrect Example:**
```theflux
user.ID = 99
```

**Corrected Example:**
```theflux
user.name = "novo_nome"
```

---

#### `OWN503` — `USE_AFTER_MOVE`
* **Severity**: `Error`
* **Source File**: [`KW_borrow.yaml`](keywords/KW_borrow.yaml)
* **Trigger**: Reading or using a variable after its ownership was transferred via move
* **Default Message**: *"Use of moved value; variable has transferred ownership and can no longer be accessed"*
* **Resolution Hint**: 💡 Borrow reference with 'borrow' or clone object instead of moving it

**Incorrect Example:**
```theflux
mut as string: a = "dado"
mut as string: b = move(a)
print(a)
```

**Corrected Example:**
```theflux
mut as string: a = "dado"
mut as string: b = borrow(a)
print(a)
```

---

#### `OWN504` — `MUTABLE_BORROW_CONFLICT`
* **Severity**: `Error`
* **Source File**: [`KW_borrow.yaml`](keywords/KW_borrow.yaml)
* **Trigger**: Conflicting borrow: attempting to access or borrow variable while active mutable borrow exists
* **Default Message**: *"Mutable borrow conflict: variable already borrowed exclusively"*
* **Resolution Hint**: 💡 Release or end the scope of the mutable borrow before accessing the original variable

**Incorrect Example:**
```theflux
mut as int64: x = 10
mut as int64: r1 = borrow_mut(x)
mut as int64: r2 = borrow(x)
```

**Corrected Example:**
```theflux
mut as int64: x = 10
mut as int64: r1 = borrow(x)
mut as int64: r2 = borrow(x)
```

---

#### `OWN505` — `COLLECTION_CANNOT_BE_IMMUTABLE`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_list.yaml`](keywords/KW_TYPE_list.yaml)
* **Trigger**: Attempt to declare dynamic collection (list, set, map) with 'imut' modifier
* **Default Message**: *"Dynamic collections cannot be immutable; use 'mut as list of <type>:'"*
* **Resolution Hint**: 💡 Declare dynamic collection with 'mut as list of <type>:' or 'mut as set of <type>:'

**Incorrect Example:**
```theflux
imut as list of int64: XS = [1, 2, 3]
```

**Corrected Example:**
```theflux
mut as list of int64: xs = [1, 2, 3]
```

---

### 5.6 Family `CON` (600–699) — Concurrency, Actors, and State Machines (FSM)

*Concurrency, channel lifecycle, and state-machine errors. Cataloged diagnostics: 3.*

#### `CON601` — `FSM_INVALID_STATE_TRANSITION`
* **Severity**: `Error`
* **Source File**: [`KW_spawn.yaml`](keywords/KW_spawn.yaml)
* **Trigger**: FSM transition to target state that is not declared or permitted from current state
* **Default Message**: *"Invalid FSM state transition: target state not permitted from current state"*
* **Resolution Hint**: 💡 Verify FSM transitions definition and add transition rule or transition through allowed state

**Incorrect Example:**
```theflux
# Transição direta de Inicializado para Finalizado sem passar por Executando
```

**Corrected Example:**
```theflux
# Seguir o ciclo de vida: Inicializado -> Executando -> Finalizado
```

---

#### `CON602` — `CHANNEL_SEND_ON_CLOSED`
* **Severity**: `Error`
* **Source File**: [`KW_spawn.yaml`](keywords/KW_spawn.yaml)
* **Trigger**: Attempt to send message or data on a closed communication channel
* **Default Message**: *"Cannot send on closed channel: channel is no longer accepting messages"*
* **Resolution Hint**: 💡 Check channel state with channelIsOpen() before sending messages

**Incorrect Example:**
```theflux
channelClose(ch)
channelSend(ch, "mensagem")
```

**Corrected Example:**
```theflux
channelSend(ch, "mensagem")
channelClose(ch)
```

---

#### `CON603` — `AGENT_MAILBOX_OVERFLOW`
* **Severity**: `Error`
* **Source File**: [`KW_agent.yaml`](keywords/KW_agent.yaml)
* **Trigger**: Agent mailbox overflow: pending messages capacity exceeded
* **Default Message**: *"Agent mailbox overflow: maximum pending messages capacity exceeded"*
* **Resolution Hint**: 💡 Increase agent mailbox quota or throttle message production rate

**Incorrect Example:**
```theflux
# Envio em loop infinito sem que o agente processe mensagens
```

**Corrected Example:**
```theflux
# Processar mensagens ou consumir a fila do agente
```

---

### 5.7 Family `RT` (700–799) — Native Runtime Execution

*Runtime failures trapped across native binaries, FVM v2, and WebAssembly VMs. Cataloged diagnostics: 9.*

#### `RT701` — `DIVISION_BY_ZERO`
* **Severity**: `Error`
* **Source File**: [`KW_OP_arithmetic.yaml`](keywords/KW_OP_arithmetic.yaml)
* **Trigger**: Division (/i or /f) or remainder (/r) operation where divisor is zero
* **Default Message**: *"Division by zero in runtime"*
* **Resolution Hint**: 💡 Add a conditional check ('route { divisor == 0 ==> ... }') before division

**Incorrect Example:**
```theflux
mut as int64: x = 10 /i 0
```

**Corrected Example:**
```theflux
route {
  divisor == 0 ==> { print("erro: zero") }
  _ ==> { mut as int64: x = 10 /i divisor }
}
```

---

#### `RT702` — `INDEX_OUT_OF_BOUNDS`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_list.yaml`](keywords/KW_TYPE_list.yaml)
* **Trigger**: Accessing collection index less than 1 or greater than collection length (1-based indexing)
* **Default Message**: *"Index out of collection bounds (1-based indexing)"*
* **Resolution Hint**: 💡 Ensure index is within range 1 to collection length

**Incorrect Example:**
```theflux
mut as list of int64: xs = [10, 20]
print(xs[3])
```

**Corrected Example:**
```theflux
mut as list of int64: xs = [10, 20]
print(xs[2])
```

---

#### `RT703` — `DECOMPRESS_QUOTA_EXCEEDED`
* **Severity**: `Error`
* **Source File**: [`KW_keep.yaml`](keywords/KW_keep.yaml)
* **Trigger**: Decompression payload exceeds maximum quota configured in DecompressQuota
* **Default Message**: *"Decompression quota exceeded in runtime (security limit violated)"*
* **Resolution Hint**: 💡 Increase DecompressQuota limit or check for compressed bomb payloads

**Incorrect Example:**
```theflux
# Leitura de payload comprimido excedendo cota de segurança
```

**Corrected Example:**
```theflux
# Ajustar a cota de segurança antes de descomprimir
```

---

#### `RT704` — `STACK_OVERFLOW`
* **Severity**: `Error`
* **Source File**: [`KW_infinite.yaml`](keywords/KW_infinite.yaml)
* **Trigger**: Excessive call stack depth from recursive functions without base case
* **Default Message**: *"Execution stack overflow (Stack Overflow): excessive recursion without termination condition"*
* **Resolution Hint**: 💡 Add a base case to terminate recursion or rewrite using iterative loops ('infinite')

**Incorrect Example:**
```theflux
function recursaoInfinita() {
  recursaoInfinita()
}
```

**Corrected Example:**
```theflux
infinite {
  # Loop iterativo sem consumir pilha de chamadas
  break
}
```

---

#### `RT705` — `OUT_OF_MEMORY`
* **Severity**: `Error`
* **Source File**: [`KW_TYPE_tensor.yaml`](keywords/KW_TYPE_tensor.yaml)
* **Trigger**: Heap memory allocation failure for tensors, buffers, or large objects
* **Default Message**: *"Out of memory: insufficient memory to allocate object in runtime"*
* **Resolution Hint**: 💡 Reduce tensor dimensions or process data in streaming chunks

**Incorrect Example:**
```theflux
# Tentativa de alocar tensor com dimensões astronômicas
mut as tensor[1000000, 1000000] of float64: t
```

**Corrected Example:**
```theflux
mut as tensor[1000, 1000] of float64: t
```

---

#### `RT706` — `MATH_DOMAIN_LOG`
* **Severity**: `Error`
* **Source File**: [`KW_OP_arithmetic.yaml`](keywords/KW_OP_arithmetic.yaml)
* **Trigger**: Logarithm calculation (log64, log10_64, log2_64) where argument is less than or equal to zero
* **Default Message**: *"Argument out of logarithm domain: expected x > 0"*
* **Resolution Hint**: 💡 Ensure value passed to logarithm is strictly positive (x > 0.0)

**Incorrect Example:**
```theflux
use MathStdLib as M
mut as float64: l = log64(0.0)
```

**Corrected Example:**
```theflux
use MathStdLib as M
route {
  x <= 0.0 ==> { print("invalido") }
  _ ==> { mut as float64: l = log64(x) }
}
```

---

#### `RT707` — `MATH_DOMAIN_SQRT`
* **Severity**: `Error`
* **Source File**: [`KW_OP_arithmetic.yaml`](keywords/KW_OP_arithmetic.yaml)
* **Trigger**: Square root or even root calculation (^r 2, squareRoot64) where radicand is negative
* **Default Message**: *"Negative radicand in even root: expected x >= 0 for real numbers"*
* **Resolution Hint**: 💡 Verify radicand is non-negative (x >= 0.0) before computing root, or use complex numbers

**Incorrect Example:**
```theflux
use MathStdLib as M
mut as float64: r = squareRoot64(-4.0)
```

**Corrected Example:**
```theflux
use MathStdLib as M
route {
  x < 0.0 ==> { print("invalido") }
  _ ==> { mut as float64: r = squareRoot64(x) }
}
```

---

#### `RT708` — `MATH_DOMAIN_TRIG`
* **Severity**: `Error`
* **Source File**: [`KW_OP_arithmetic.yaml`](keywords/KW_OP_arithmetic.yaml)
* **Trigger**: Inverse trigonometric function calculation (asin, acos) with argument outside interval [-1.0, 1.0]
* **Default Message**: *"Argument out of inverse trigonometric domain: expected -1.0 <= x <= 1.0"*
* **Resolution Hint**: 💡 Clamp argument to interval [-1.0, 1.0] before calling asin or acos

**Incorrect Example:**
```theflux
use MathStdLib as M
mut as float64: a = asin64(2.0)
```

**Corrected Example:**
```theflux
use MathStdLib as M
route {
  (x < -1.0) or (x > 1.0) ==> { print("invalido") }
  _ ==> { mut as float64: a = asin64(x) }
}
```

---

#### `RT709` — `MATH_POWER_UNDEFINED`
* **Severity**: `Error`
* **Source File**: [`KW_OP_arithmetic.yaml`](keywords/KW_OP_arithmetic.yaml)
* **Trigger**: Exponentiation calculation (^e or powerFloat64) with zero base and non-positive exponent
* **Default Message**: *"Undefined power for zero base and non-positive exponent"*
* **Resolution Hint**: 💡 Avoid raising zero to exponents less than or equal to zero (0^0 or 0^(-k))

**Incorrect Example:**
```theflux
use MathStdLib as M
mut as float64: p = powerFloat64(0.0, -1.0)
```

**Corrected Example:**
```theflux
use MathStdLib as M
route {
  (b == 0.0) and (e <= 0.0) ==> { print("indefinido") }
  _ ==> { mut as float64: p = powerFloat64(b, e) }
}
```

---

### 5.8 Family `POLY` (001–003) — Foreign Units and Polyglot Toolchains

*Diagnostics from the real polyglot subsystem (`foreign`, `inline`, `extern file`). Cataloged diagnostics: 3.*

#### `POLY001` — `POLYGLOT_TOOLCHAIN_MISSING`
* **Severity**: `Error`
* **Source File**: [`KW_foreign.yaml`](keywords/KW_foreign.yaml)
* **Trigger**: Required native compiler/toolchain for a `foreign` unit or `inline "<lang>"` block is not present on PATH or configured via `--foreign-cc` / `polyglot.toml`
* **Default Message**: *"Required native compiler or toolchain for the requested foreign language was not found on the system"*
* **Resolution Hint**: 💡 Install the missing toolchain (e.g. clang, rustc, zig, fpc, flang, nasm, go, nvcc, python) or configure '--foreign-cc <lang>=<cmd>' / polyglot.toml; run 'fluxbuilder --polyglot-probe'

**Incorrect Example:**
```theflux
foreign "fortran" {
   ! Executed without flang/gfortran installed -> [POLY001 - POLYGLOT_TOOLCHAIN_MISSING]
}
program (Main) { }
```

**Corrected Example:**
```theflux
# Check toolchains with 'fluxbuilder --polyglot-probe' before compiling:
foreign "c" {
   #include <stdint.h>
   int64_t ok_fn(int64_t x) { return x + 1; }
}
extern "c" contract (OkC) { op okFn = "ok_fn" (as int64: x) as int64 }
program (Main) {
   unsafe { print(okFn(41)) }
}
```

---

#### `POLY002` — `POLYGLOT_COMPILE_ERROR`
* **Severity**: `Error`
* **Source File**: [`KW_foreign.yaml`](keywords/KW_foreign.yaml)
* **Trigger**: Compilation error inside foreign unit or FFI/ABI invocation failure in polyglot runtime
* **Default Message**: *"Failed to compile foreign polyglot unit or C-ABI signature mismatch"*
* **Resolution Hint**: 💡 Check syntax in the source language, exported symbol annotations (e.g. extern "C" / //export), and TheFlux contract parameter types

**Incorrect Example:**
```theflux
foreign "c" {
   int64_t broken( { return 1; }
}
program (Main) { }
```

**Corrected Example:**
```theflux
foreign "c" {
   #include <stdint.h>
   int64_t valid_fn(int64_t a) { return a * 2; }
}
program (Main) { }
```

---

#### `POLY003` — `FOREIGN_UNSUPPORTED_TARGET`
* **Severity**: `Error`
* **Source File**: [`KW_foreign.yaml`](keywords/KW_foreign.yaml)
* **Trigger**: Use of `foreign` block, polyglot `inline "<lang>"` expression, or `extern ... file` on an incompatible target such as WebAssembly (`wat-*`/`was-*`)
* **Default Message**: *"Polyglot foreign unit is incompatible with the selected compilation target (wat-*/was-*)"*
* **Resolution Hint**: 💡 Foreign blocks and native polyglot inline blocks require host/native targets; compile with '--target llvm', '--target in', '--target vm', or '--target vmr'

**Incorrect Example:**
```theflux
foreign "c" {
   int64_t host_only(int64_t x) { return x; }
}
# Compiled with --target was-1.0 -> [POLY003 - FOREIGN_UNSUPPORTED_TARGET]
```

**Corrected Example:**
```theflux
# Compile with '--target llvm', '--target in', or '--target vmr':
foreign "c" {
   #include <stdint.h>
   int64_t host_ok(int64_t x) { return x; }
}
program (Main) { }
```

---

## 🧩 6. Internal Codes `E0001–E0010`, EBNF Reference, and CLI Tooling

### 6.1 Internal Semantic Codes (`E0001–E0010` — `CompilerLib`)
In addition to the 9 YAML-documented families, internal semantic checkers (`MutabilityChecker.fdsl`, `OwnershipChecker.fdsl`, `TypeChecker.fdsl`, `ContractChecker.fdsl`, `EmitChecker.fdsl`) and [`DiagnosticCatalog.fdsl`](../../src/CompilerLib/semantic/DiagnosticCatalog.fdsl) maintain handlers for legacy codes `E0001`–`E0010`:

| Code | Description (`DiagnosticCatalog::diagnosticExplain`) | Canonical Equivalent |
| :---: | :--- | :--- |
| `E0001` | Symbol not found. Check if variable or function is declared. | `SEM303` |
| `E0002` | Reassignment to immutable variable. Declare with 'mut' if modification is needed. | `OWN501` |
| `E0003` | Type mismatch. The expression type does not match target type. | `TYP499` |
| `E0004` | Invalid capitalization convention. Agents/contracts must be PascalCase, vars/ops camelCase. | `SEM330` / `SEM331` / `SEM341` |
| `E0005` | Use after move. The value has already been transferred. | `OWN503` |
| `E0006` | Contract implementation incomplete. Agent must implement all contract operations. | `SEM340` |
| `E0007` | Missing emit in operation body. All branches must produce an emit. | `SEM350` / `SEM351` |
| `E0008` | Duplicate declaration of identifier in the same scope. | `SEM304` |
| `E0009` | Invalid argument count in call. | `SEM` (aridade) |
| `E0010` | Module import not found. | `IMP201` |

### 6.2 Formal `diagnostic_code` Production in `TheFlux.ebnf`
The formal grammar [`TheFlux.ebnf`](TheFlux.ebnf) defines `diagnostic_code` containing: `LEX001`, `LEX002`, `LEX003`, `LEX004`, `LEX005`, `LEX006`, `LEX007`, `PAR001`, `PAR002`, `PAR003`, `PAR004`, `PAR005`, `PAR006`, `PAR007`, `PAR008`, `SEM001`, `SEM002`, `SEM003`, `SEM004`, `SEM005`, `SEM006`, `SEM007`, `SEM008`, `SEM009`, `SEM010`, `SEM011`, `SEM012`, `SEM013`, `SEM014`, `SEM015`, `SEM016`, `SEM017`, `SEM018`, `SEM019`, `POLY001`, `POLY002`, `POLY003`, `SUG001`. *(Note: `PAR001..PAR008` correspond to `SYN100..SYN161`, `SEM001..SEM015` correspond to `SEM301..SEM372`/`OWN`/`TYP`, `SEM016` is reserved for planned `--freestanding` mode, and `SUG001` denotes style suggestions.)*

### 6.3 CLI `fluxc --explain` & Verification Commands
```powershell
# Query official explanation and hint directly via native compiler:
.\bin\fluxc.exe --explain SEM017
.\bin\fluxc.exe --explain POLY001
.\bin\fluxc.exe --explain RT701

# Validate error catalog & bilingual parity (0 failures, 100% hints):
python scripts/docs/sync_errors_catalog.py --validate-only
python scripts/docs/check_i18n_parity.py

# Run full compliance suites (canonical programs & EXPECT_ERROR fixtures):
python examples/00_compliance_wast.py --jobs 6
python examples/01_compliance_all.py --ca --jobs 6
python examples/02_compliance_wasmer.py --ca --jobs 6
```

---

## ✅ 7. Coverage by Source YAML File (30 `KW_*.yaml` files, 89 codes)

- [`KW_LITERAL_bool.yaml`](keywords/KW_LITERAL_bool.yaml): `LEX010`, `TYP441`, `TYP442`, `TYP443`
- [`KW_LITERAL_float.yaml`](keywords/KW_LITERAL_float.yaml): `LEX007`
- [`KW_LITERAL_string.yaml`](keywords/KW_LITERAL_string.yaml): `LEX002`, `LEX004`
- [`KW_OP_arithmetic.yaml`](keywords/KW_OP_arithmetic.yaml): `RT701`, `RT706`, `RT707`, `RT708`, `RT709`
- [`KW_TYPE_complex.yaml`](keywords/KW_TYPE_complex.yaml): `TYP411`, `TYP412`, `TYP413`, `TYP414`
- [`KW_TYPE_float.yaml`](keywords/KW_TYPE_float.yaml): `TYP421`, `TYP422`, `TYP423`
- [`KW_TYPE_int.yaml`](keywords/KW_TYPE_int.yaml): `SEM301`, `TYP401`, `TYP402`, `TYP403`, `TYP404`
- [`KW_TYPE_list.yaml`](keywords/KW_TYPE_list.yaml): `SYN160`, `OWN505`, `RT702`
- [`KW_TYPE_set.yaml`](keywords/KW_TYPE_set.yaml): `SYN161`
- [`KW_TYPE_string.yaml`](keywords/KW_TYPE_string.yaml): `TYP431`, `TYP432`, `TYP433`, `TYP434`
- [`KW_TYPE_tensor.yaml`](keywords/KW_TYPE_tensor.yaml): `SYN150`, `SYN151`, `RT705`
- [`KW_agent.yaml`](keywords/KW_agent.yaml): `SEM340`, `SEM341`, `SEM342`, `CON603`
- [`KW_borrow.yaml`](keywords/KW_borrow.yaml): `OWN503`, `OWN504`
- [`KW_comments.yaml`](keywords/KW_comments.yaml): `LEX001`, `LEX003`, `LEX005`, `LEX006`
- [`KW_contract.yaml`](keywords/KW_contract.yaml): `SYN130`, `SEM330`, `SEM331`
- [`KW_emit.yaml`](keywords/KW_emit.yaml): `SEM350`, `SEM351`, `TYP450`
- [`KW_enum.yaml`](keywords/KW_enum.yaml): `SEM370`, `SEM371`, `SEM372`
- [`KW_extern.yaml`](keywords/KW_extern.yaml): `SEM019`
- [`KW_foreign.yaml`](keywords/KW_foreign.yaml): `POLY001`, `POLY002`, `POLY003`
- [`KW_imut.yaml`](keywords/KW_imut.yaml): `SEM305`, `SEM307`, `OWN501`, `OWN502`
- [`KW_infinite.yaml`](keywords/KW_infinite.yaml): `RT704`
- [`KW_inline.yaml`](keywords/KW_inline.yaml): `SEM018`
- [`KW_keep.yaml`](keywords/KW_keep.yaml): `RT703`
- [`KW_mut.yaml`](keywords/KW_mut.yaml): `SYN105`, `SEM303`, `SEM304`, `SEM306`
- [`KW_program.yaml`](keywords/KW_program.yaml): `SYN100`, `SYN140`, `SEM016`, `SEM310`, `SEM311`, `SEM312`, `TYP499`
- [`KW_route.yaml`](keywords/KW_route.yaml): `SYN120`, `SEM320`
- [`KW_spawn.yaml`](keywords/KW_spawn.yaml): `CON601`, `CON602`
- [`KW_struct.yaml`](keywords/KW_struct.yaml): `SEM360`, `SEM361`, `SEM362`, `SEM363`
- [`KW_unsafe.yaml`](keywords/KW_unsafe.yaml): `SEM017`
- [`KW_use.yaml`](keywords/KW_use.yaml): `IMP201`, `IMP202`, `IMP203`, `IMP204`
