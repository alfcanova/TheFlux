# 📚 Standard Modular Library Architecture (`*StdLib`) for TheFlux

> **Status**: ✅ Certified on v1.2.0 (`in`, FVM v2 `vm`/`vmr`, `llvm`, `wat`/`was` 1.0/2.0/3.0)  
> **Canonical Reference Case**: `stdlib/MathStdLib/`

---

> [!IMPORTANT]
> ### ⚠️ UNIVERSAL LANGUAGE CONTRACT
> The architectural guidelines, naming conventions, directory topologies, domain contracts, declarative manifests (`use`), and transparent fusion mechanisms defined in this document are **mandatory, universal language standards of TheFlux**.
>
> **This architecture strictly governs all 37 standard libraries (`*StdLib`) in the TheFlux ecosystem** (e.g., `ThreadStdLib`, `NetStdLib`, `IoStdLib`, `CompressStdLib`, `DbStdLib`, `LinAlgStdLib`, `SimdStdLib`, `LowLevelStdLib`, etc.), as well as all future modular standard libraries. The **`MathStdLib`** implementation detailed herein serves as the **canonical reference model** for the entire platform.

---

## 📦 0. Catalog of the 37 Standard Libraries Across the 4 Architectural Pillars

| 🔤 1. Core, Text & OO | 📊 2. Structures & State | 🧮 3. Math & Graphics | 🌐 4. System, I/O & Network |
|---|---|---|---|
| ✅ [`CharStdLib`](stdlibs/CharStdLib.md) | ✅ [`CompressStdLib`](stdlibs/CompressStdLib.md) | ✅ [`FinStdLib`](stdlibs/FinStdLib.md) | ✅ [`ArchiveStdLib`](stdlibs/ArchiveStdLib.md) |
| ✅ [`ConvertStdLib`](stdlibs/ConvertStdLib.md) | ✅ [`DateTimeStdLib`](stdlibs/DateTimeStdLib.md) | ✅ [`GraphPlotStdLib`](stdlibs/GraphPlotStdLib.md) | ✅ [`GfxStdLib`](stdlibs/GfxStdLib.md) |
| ✅ [`DebugStdLib`](stdlibs/DebugStdLib.md) | ✅ [`DbStdLib`](stdlibs/DbStdLib.md) | ✅ [`HashStdLib`](stdlibs/HashStdLib.md) | ✅ [`GuiStdLib`](stdlibs/GuiStdLib.md) |
| ✅ [`DslStdLib`](stdlibs/DslStdLib.md) | ✅ [`FsmStdLib`](stdlibs/FsmStdLib.md) | ✅ [`LinAlgStdLib`](stdlibs/LinAlgStdLib.md) | ✅ [`IoStdLib`](stdlibs/IoStdLib.md) |
| ✅ [`FileSignatureStdLib`](stdlibs/FileSignatureStdLib.md) | ✅ [`ListStdLib`](stdlibs/ListStdLib.md) | ✅ [`MathStdLib`](stdlibs/MathStdLib.md) | ✅ [`LowLevelStdLib`](stdlibs/LowLevelStdLib.md) |
| ✅ [`OoStdLib`](stdlibs/OoStdLib.md) | ✅ [`RandomStdLib`](stdlibs/RandomStdLib.md) | ✅ [`SimdStdLib`](stdlibs/SimdStdLib.md) | ✅ [`NativeGfxStdLib`](stdlibs/NativeGfxStdLib.md) |
| ✅ [`FormatStdLib`](stdlibs/FormatStdLib.md) | ✅ [`MapStdLib`](stdlibs/MapStdLib.md) | ✅ [`PhysStdLib`](stdlibs/PhysStdLib.md) | ✅ [`NetStdLib`](stdlibs/NetStdLib.md) |
| ✅ [`RegexStdLib`](stdlibs/RegexStdLib.md) | ✅ [`SetStdLib`](stdlibs/SetStdLib.md) | ✅ [`StatStdLib`](stdlibs/StatStdLib.md) | ✅ [`OsStdLib`](stdlibs/OsStdLib.md) |
| ✅ [`StringStdLib`](stdlibs/StringStdLib.md) | ✅ [`StructStdLib`](stdlibs/StructStdLib.md) | ✅ [`SymbolicStdLib`](stdlibs/SymbolicStdLib.md) | ✅ [`RuntimeStdLib`](stdlibs/RuntimeStdLib.md) |
| | | | ✅ [`ThreadStdLib`](stdlibs/ThreadStdLib.md) |

*Total: 37 modular Standard Libraries in FDSL (`.fdsl`) totaling **266 cohesive domain modules** (**303 `.fdsl` files**) and **2,466 contract operations** verified under v1.2.0 (`in`, FVM v2 `vm`/`vmr`, `llvm`, `wat`/`was` 1.0/2.0/3.0).*

---

## 🎯 1. Architectural Principles and Design Guidelines

### 1.1 Flat Directory Structure with Mandatory `StdLib` Suffix
Each standard library is encapsulated within its own dedicated directory directly under `stdlib/`, bearing the required `StdLib` suffix. All functional modules reside **strictly at the folder root level**, with no nested subdirectories (such as `trig/` or `io/`), ensuring navigational simplicity and deterministic import resolution:

```text
stdlib/
└── <Name>StdLib/                       # E.g.: MathStdLib, NetStdLib, LowLevelStdLib
    ├── <Name>StdLib.fdsl               # Master Aggregator File (Declarative Manifest)
    ├── <DomainA>.fdsl                  # Contract + Constants + Ops for Domain A
    ├── <DomainB>.fdsl                  # Contract + Constants + Ops for Domain B
    └── <DomainC>.fdsl                  # Contract + Constants + Ops for Domain C
```

### 1.2 The Master Aggregator File: Manifest, Public Types, and Shared Infrastructure
The master file must be named `<Name>StdLib/<Name>StdLib.fdsl`. It acts as the **Declarative Manifest, Public Type Interface, and Shared Infrastructure Provider** for the library:
1. **Shared Public Type Declarations**: When a library exposes structures (`struct`) or enumerations (`enum`) shared across multiple domains (such as `DecompressQuota` in `CompressStdLib`, `FinDecimal` in `FinStdLib`, or `SymbolicNode` in `SymbolicStdLib`), they are declared at the top of the master aggregator file.
2. **Shared General Utility Operations (`op _*`)**: Auxiliary internal operations consumed by **two or more `.fdsl` files** (such as `_fmtStrLen`, `_fmtCharAt`, `_listContains`, `_extractStructType`) reside directly inside the master agent body: `agent (<Name>StdLib) { op _... ==> { ... } }`.
3. **Explicit Module Declarations**: Lists every domain module that belongs to the library via `use <Module>` or `use <Module>.fdsl`.
4. **Strict Isolation Against Foreign Files**: The compiler loads **only the modules declared in the manifest**. Any unreferenced or temporary file placed in the directory is **completely ignored**.
5. **Strict Typo Detection and Rejection**: Declaring a missing or misspelled module (e.g., `use Trignometry`) immediately triggers an import error (`IMP201`), preventing silent omissions.

### 1.3 Contracts, Constants, and Operations in Domain Modules
To maximize cohesion, modularity, and functional independence:
1. **Golden Rule for Child Files**: **Every domain `.fdsl` file in a modular library must define a formal domain contract** (`contract (<Domain>Contract)` + `agent (<Name>StdLib) impl <DomainContract> { ... }`, or `extern "<abi>" from "<origin>" contract (<Domain>Contract)` for direct system FFI bindings in `LowLevelStdLib`). Orphan helper files without contracts are not permitted.
2. **File-Private Helpers**: Any internal helper (`op _*`) used by **a single `.fdsl` file** must reside strictly inside that file (e.g., `_fmtOrd` and `_fmtChr` in `FormatEncoding.fdsl`, or `_fmtCharToHexDigit` in `FormatYaml.fdsl`).
3. **Domain-Scoped Constants**: Constants belong directly inside the domain module that governs them (for instance, `PI64`, `E64`, etc. live in `MathConstants.fdsl`) and are unified into the merged agent at compile time.
4. **Self-Contained Domain Contracts**: Each domain `.fdsl` file declares its dedicated domain contract and corresponding implementation.

### 1.4 Transparent Fusion Mechanism (*Transparent Fusion*)
The self-hosted compiler import resolver ([`src/CompilerLib/parser/ImportResolver.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/parser/ImportResolver.fdsl)) performs static transparent fusion:
1. Detects when a `use` target resolves to a modular directory (`stdlib/<Name>StdLib`).
2. Loads and parses `<Name>StdLib/<Name>StdLib.fdsl`.
3. Extracts the domain module list declared via `use` inside the manifest.
4. Parses each listed domain module and merges its artifacts into the master unit:
   - **Operations (`ops`)**: Merged into the unified agent body.
   - **Constants (`imut`)**: Exposed across all domain operations.
   - **Contracts (`contract` / `extern contract` / `impl`)**: Registered in both the domain and master agent symbols.
   - **Functions, Structs, Enums, and Macros**: Merged transparently.
5. Clears internal manifest `use` directives once loaded so the caller scope does not re-resolve them externally.
6. Registers the agent under its canonical name and aliases, guaranteeing consistent lowering across native (`in`, FVM v2 `vm`/`vmr`, `llvm`) and WebAssembly (`wat`/`was` 1.0, 2.0, and 3.0) targets.

---

## 📐 2. Canonical Reference Example: `MathStdLib`

The **`MathStdLib`** library exemplifies full compliance with this architecture.

### 2.1 File Layout of `stdlib/MathStdLib/`

```text
stdlib/
└── MathStdLib/
    ├── MathStdLib.fdsl                # Pure Manifest: 10 'use' declarations + base agent
    ├── MathConstants.fdsl             # MathConstantsContract + 45 precision constants
    ├── BasicArithmetic.fdsl           # BasicArithmeticContract + canonical arithmetic ops
    ├── FloatElementary.fdsl           # FloatElementaryContract + abs, sign, min, max
    ├── RootsAndRounding.fdsl          # RootsAndRoundingContract + sqrt and rounding ops
    ├── ExponentialLog.fdsl            # ExponentialLogContract + pow, exp, logarithms
    ├── Trigonometry.fdsl              # TrigonometryContract + full trigonometric suite
    ├── Hyperbolic.fdsl                # HyperbolicContract + hyperbolic curves
    ├── AngleConversion.fdsl           # AngleConversionContract + deg/rad conversions
    ├── Combinatorics.fdsl             # CombinatoricsContract + factorials, permutations
    └── SpecialFunctions.fdsl          # SpecialFunctionsContract + erf, gamma, beta, etc.
```

### 2.2 Master Aggregator Code (`stdlib/MathStdLib/MathStdLib.fdsl`)
```flux
#L ==============================================================================
#L MathStdLib - Biblioteca Padrao Matematica 100% Nativa em TheFlux
#L Arquivo Agregador Mestre: Manifesto Declarativo de Modulos de Dominio
#L ==============================================================================

use MathConstants
use BasicArithmetic
use FloatElementary
use RootsAndRounding
use ExponentialLog
use Trigonometry
use Hyperbolic
use AngleConversion
use Combinatorics
use SpecialFunctions

agent (MathStdLib) {
}
```

> [!NOTE]
> The parser supports both the idiomatic `use Trigonometry` form and the explicit extension `use Trigonometry.fdsl` form.

### 2.3 Domain Module with Precision Constants (`stdlib/MathStdLib/MathConstants.fdsl`)
```flux
contract (MathConstantsContract) {
      op pi64 () as float64
      op pi32 () as float32
      op pi16 () as float16
      op e64 () as float64
      ...
}

agent (MathStdLib) impl MathConstantsContract {
      #B Constantes Matematicas Multi-Precisao (Derivadas por Cast da Ancora 64-bit) B#
      imut as float64: PI64 = 3.14159265358979323846264338327
      imut as float32: PI32 = PI64 as float32
      imut as float16: PI16 = PI64 as float16
      imut as float64: E64 = 2.71828182845904523536028747135
      ...

      op pi64 () as float64 ==> {
            imut as float64: res = PI64
            emit(nice, res, "ok")
      }
      op pi32 () as float32 ==> {
            imut as float32: res = PI32
            emit(nice, res, "ok")
      }
      ...
}
```

### 2.4 Functional Domain Module (`stdlib/MathStdLib/Trigonometry.fdsl`)
```flux
contract (TrigonometryContract) {
      op sin64 (as float64: radians) as float64
      op cos64 (as float64: radians) as float64
      op sin32 (as float32: radians) as float32
      op cos32 (as float32: radians) as float32
      op sen64 (as float64: radians) as float64
      op sen32 (as float32: radians) as float32
      ...
}

agent (MathStdLib) impl TrigonometryContract {
      op sin64 (as float64: radians) as float64 ==> {
            ...
      }
      op cos64 (as float64: radians) as float64 ==> {
            mut as float64: res = (sin64(radians + 1.570796326794896557998981734272)).val
            emit(nice, res, "ok")
      }
      op sen64 (as float64: radians) as float64 ==> {
            mut as float64: res = (sin64(radians)).val
            emit(nice, res, "ok")
      }
      ...
}
```

---

## 🚀 3. User Import Modalities

TheFlux supports two complementary import modalities for modular `*StdLib` libraries:

### 3.1 Modality 1: Broad Library Import (`use MathStdLib`)
Imports the entire library, exposing all operations from all domain modules declared in the manifest:

```flux
use MathStdLib

program (ExampleOfBroadImport) {
      println("==================================================")
      println("  Broad Import Demonstration: use MathStdLib")
      println("==================================================")

      mut as float64: c64 = MathStdLib::cos64(0.0)
      mut as float64: s64 = MathStdLib::sen64(0.0)
      mut as float32: c32 = MathStdLib::cos32(0.0)

      println("1. cos64(0.0) = " + c64)
      println("2. sen64(0.0) = " + s64)
      println("3. cos32(0.0) = " + c32)
}
```

### 3.2 Modality 2: Scoped Domain Import (`use MathStdLib::Trigonometry::cos64`)
Imports specific operations or groups from a domain module cleanly into local scope:

```flux
use MathStdLib::Trigonometry::cos64

program (ExampleOfSpecificImport) {
      println("==================================================")
      println("  Domain-Scoped Import Demonstration")
      println("==================================================")

      mut as float64: c64 = cos64(0.0)
      println("1. Resolved operation: cos64(0.0) = " + c64)
}
```

Group imports from a single domain are also supported:
```flux
use MathStdLib::Trigonometry::{cos64, sin64, sen64}
```

---

## ⚙️ 4. Self-Hosted Compiler Architecture

| Component | Source File | Responsibility |
|---|---|---|
| **AST Arena** | [`src/CompilerLib/parser/AstArena.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/parser/AstArena.fdsl) | Stores `UseOp` and `UseGroup` AST nodes with hierarchical `::` module paths. |
| **Declaration Parser** | [`src/CompilerLib/parser/ParseDecls.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/parser/ParseDecls.fdsl) | Parses multi-segment `use` paths and optional `.fdsl` extensions. |
| **Import Resolver** | [`src/CompilerLib/parser/ImportResolver.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/parser/ImportResolver.fdsl) | - Discovers `<Dir>/<Dir>.fdsl` modular folders<br>- Validates manifest `use` directives strictly<br>- Isolates undeclared files<br>- Transparently fuses agents, contracts (`contract` and `extern "..." contract`), and public types<br>- Strips internal manifest directives to prevent caller scope pollution. |

---

## 🧪 5. Multi-Backend Compliance Results

All contract usage suites across the 37 standard libraries are verified inside the canonical suite ([`examples/Canon/`](file:///D:/Projetos/TheFlux/examples/Canon) — 396 programs audited via [`examples/01_compliance_all.py`](file:///D:/Projetos/TheFlux/examples/01_compliance_all.py)), ensuring parity across `in`, FVM v2 (`vm`/`vmr`), native `llvm` (backed by Rust `libfluxrt.a`), and WebAssembly 1.0/2.0/3.0 (`wat`/`was`), with explicit `🟦` (`SEM018`/`SEM019`/`POLY003`) guards where physical CPU or host-OS FFI operations are intentionally unsupported in the WebAssembly sandbox:

```text
python examples/01_compliance_all.py --ca --jobs 6
# Result: 396/396 green (3,960/3,960 sub-checks green, 0 errors, 0 regressions)
```

---

## 📋 6. Implementation History and Phases

- [x] **Phase 1**: Multi-segment `::` path support in declaration parsing and AST nodes.
- [x] **Phase 2**: Flat modular discovery, transparent fusion, broad (`use Lib`) and scoped (`use Lib::op`) resolution.
- [x] **Phase 3–7**: Modular decomposition of `MathStdLib` (`10` domain modules, pure manifest, domain-scoped constants).
- [x] **Phase 8**: Universal migration of all 37 standard libraries to modular `stdlib/<LibName>/` folders.
- [x] **Phase 9 (v1.2.0)**: Complete elimination of stubs and map simulations:
  - `LowLevelStdLib` rewritten over real unmanaged RAM (`rawptr`), atomics, TLS, CPU intrinsics, polyglot dynamic loading, and direct OS FFI (`LowLevelSysLibc`, `LowLevelSysPosix`, `LowLevelSysWin32`) — **17 domains, 269 ops**.
  - Real implementations across `HashStdLib` (**9 domains** with SHA-2/SHA-3/BLAKE2/BLAKE3/Ascon), `OsStdLib` (`OsHardware.fdsl` — **5 domains, 73 ops**), `NetStdLib` (`ws2_32`/POSIX), `StructStdLib` (`repr(C)` via compiler metadata), `RuntimeStdLib`, `DslStdLib`, `GfxStdLib`/`GuiStdLib`, and `NativeGfxStdLib` (Win32 GDI + X11/SoftCanvas).
  - Full self-hosted resolution in [`src/CompilerLib/parser/ImportResolver.fdsl`](file:///D:/Projetos/TheFlux/src/CompilerLib/parser/ImportResolver.fdsl).

---

## 🏛️ 7. Complete Inventory of the 37 Modular Standard Libraries

| # | Standard Library | Physical Directory | Cohesive Domains | Master Manifest |
|---|---|---|---|---|
| 1 | **`ArchiveStdLib`** | [`stdlib/ArchiveStdLib/`](file:///D:/Projetos/TheFlux/stdlib/ArchiveStdLib) | 1 domain | [`ArchiveStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/ArchiveStdLib/ArchiveStdLib.fdsl) |
| 2 | **`CharStdLib`** | [`stdlib/CharStdLib/`](file:///D:/Projetos/TheFlux/stdlib/CharStdLib) | 6 domains | [`CharStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/CharStdLib/CharStdLib.fdsl) |
| 3 | **`CompressStdLib`** | [`stdlib/CompressStdLib/`](file:///D:/Projetos/TheFlux/stdlib/CompressStdLib) | 8 domains | [`CompressStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/CompressStdLib/CompressStdLib.fdsl) |
| 4 | **`ConvertStdLib`** | [`stdlib/ConvertStdLib/`](file:///D:/Projetos/TheFlux/stdlib/ConvertStdLib) | 6 domains | [`ConvertStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/ConvertStdLib/ConvertStdLib.fdsl) |
| 5 | **`DateTimeStdLib`** | [`stdlib/DateTimeStdLib/`](file:///D:/Projetos/TheFlux/stdlib/DateTimeStdLib) | 6 domains | [`DateTimeStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/DateTimeStdLib/DateTimeStdLib.fdsl) |
| 6 | **`DbStdLib`** | [`stdlib/DbStdLib/`](file:///D:/Projetos/TheFlux/stdlib/DbStdLib) | 7 domains | [`DbStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/DbStdLib/DbStdLib.fdsl) |
| 7 | **`DebugStdLib`** | [`stdlib/DebugStdLib/`](file:///D:/Projetos/TheFlux/stdlib/DebugStdLib) | 8 domains | [`DebugStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/DebugStdLib/DebugStdLib.fdsl) |
| 8 | **`DslStdLib`** | [`stdlib/DslStdLib/`](file:///D:/Projetos/TheFlux/stdlib/DslStdLib) | 6 domains | [`DslStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/DslStdLib/DslStdLib.fdsl) |
| 9 | **`FileSignatureStdLib`** | [`stdlib/FileSignatureStdLib/`](file:///D:/Projetos/TheFlux/stdlib/FileSignatureStdLib) | 4 domains | [`FileSignatureStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/FileSignatureStdLib/FileSignatureStdLib.fdsl) |
| 10 | **`FinStdLib`** | [`stdlib/FinStdLib/`](file:///D:/Projetos/TheFlux/stdlib/FinStdLib) | 7 domains | [`FinStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/FinStdLib/FinStdLib.fdsl) |
| 11 | **`FormatStdLib`** | [`stdlib/FormatStdLib/`](file:///D:/Projetos/TheFlux/stdlib/FormatStdLib) | 5 domains | [`FormatStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/FormatStdLib/FormatStdLib.fdsl) |
| 12 | **`FsmStdLib`** | [`stdlib/FsmStdLib/`](file:///D:/Projetos/TheFlux/stdlib/FsmStdLib) | 5 domains | [`FsmStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/FsmStdLib/FsmStdLib.fdsl) |
| 13 | **`GfxStdLib`** | [`stdlib/GfxStdLib/`](file:///D:/Projetos/TheFlux/stdlib/GfxStdLib) | 9 domains | [`GfxStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/GfxStdLib/GfxStdLib.fdsl) |
| 14 | **`GraphPlotStdLib`** | [`stdlib/GraphPlotStdLib/`](file:///D:/Projetos/TheFlux/stdlib/GraphPlotStdLib) | 12 domains | [`GraphPlotStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/GraphPlotStdLib/GraphPlotStdLib.fdsl) |
| 15 | **`GuiStdLib`** | [`stdlib/GuiStdLib/`](file:///D:/Projetos/TheFlux/stdlib/GuiStdLib) | 9 domains | [`GuiStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/GuiStdLib/GuiStdLib.fdsl) |
| 16 | **`HashStdLib`** | [`stdlib/HashStdLib/`](file:///D:/Projetos/TheFlux/stdlib/HashStdLib) | 9 domains | [`HashStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/HashStdLib/HashStdLib.fdsl) |
| 17 | **`IoStdLib`** | [`stdlib/IoStdLib/`](file:///D:/Projetos/TheFlux/stdlib/IoStdLib) | 9 domains | [`IoStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/IoStdLib/IoStdLib.fdsl) |
| 18 | **`LinAlgStdLib`** | [`stdlib/LinAlgStdLib/`](file:///D:/Projetos/TheFlux/stdlib/LinAlgStdLib) | 16 domains | [`LinAlgStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/LinAlgStdLib/LinAlgStdLib.fdsl) |
| 19 | **`ListStdLib`** | [`stdlib/ListStdLib/`](file:///D:/Projetos/TheFlux/stdlib/ListStdLib) | 9 domains | [`ListStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/ListStdLib/ListStdLib.fdsl) |
| 20 | **`LowLevelStdLib`** | [`stdlib/LowLevelStdLib/`](file:///D:/Projetos/TheFlux/stdlib/LowLevelStdLib) | 17 domains | [`LowLevelStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/LowLevelStdLib/LowLevelStdLib.fdsl) |
| 21 | **`MapStdLib`** | [`stdlib/MapStdLib/`](file:///D:/Projetos/TheFlux/stdlib/MapStdLib) | 10 domains | [`MapStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/MapStdLib/MapStdLib.fdsl) |
| 22 | **`MathStdLib`** | [`stdlib/MathStdLib/`](file:///D:/Projetos/TheFlux/stdlib/MathStdLib) | 10 domains | [`MathStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/MathStdLib/MathStdLib.fdsl) |
| 23 | **`NativeGfxStdLib`** | [`stdlib/NativeGfxStdLib/`](file:///D:/Projetos/TheFlux/stdlib/NativeGfxStdLib) | 3 domains | [`NativeGfxStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/NativeGfxStdLib/NativeGfxStdLib.fdsl) |
| 24 | **`NetStdLib`** | [`stdlib/NetStdLib/`](file:///D:/Projetos/TheFlux/stdlib/NetStdLib) | 4 domains | [`NetStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/NetStdLib/NetStdLib.fdsl) |
| 25 | **`OoStdLib`** | [`stdlib/OoStdLib/`](file:///D:/Projetos/TheFlux/stdlib/OoStdLib) | 5 domains | [`OoStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/OoStdLib/OoStdLib.fdsl) |
| 26 | **`OsStdLib`** | [`stdlib/OsStdLib/`](file:///D:/Projetos/TheFlux/stdlib/OsStdLib) | 5 domains | [`OsStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/OsStdLib/OsStdLib.fdsl) |
| 27 | **`PhysStdLib`** | [`stdlib/PhysStdLib/`](file:///D:/Projetos/TheFlux/stdlib/PhysStdLib) | 10 domains | [`PhysStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/PhysStdLib/PhysStdLib.fdsl) |
| 28 | **`RandomStdLib`** | [`stdlib/RandomStdLib/`](file:///D:/Projetos/TheFlux/stdlib/RandomStdLib) | 4 domains | [`RandomStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/RandomStdLib/RandomStdLib.fdsl) |
| 29 | **`RegexStdLib`** | [`stdlib/RegexStdLib/`](file:///D:/Projetos/TheFlux/stdlib/RegexStdLib) | 5 domains | [`RegexStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/RegexStdLib/RegexStdLib.fdsl) |
| 30 | **`RuntimeStdLib`** | [`stdlib/RuntimeStdLib/`](file:///D:/Projetos/TheFlux/stdlib/RuntimeStdLib) | 4 domains | [`RuntimeStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/RuntimeStdLib/RuntimeStdLib.fdsl) |
| 31 | **`SetStdLib`** | [`stdlib/SetStdLib/`](file:///D:/Projetos/TheFlux/stdlib/SetStdLib) | 10 domains | [`SetStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/SetStdLib/SetStdLib.fdsl) |
| 32 | **`SimdStdLib`** | [`stdlib/SimdStdLib/`](file:///D:/Projetos/TheFlux/stdlib/SimdStdLib) | 4 domains | [`SimdStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/SimdStdLib/SimdStdLib.fdsl) |
| 33 | **`StatStdLib`** | [`stdlib/StatStdLib/`](file:///D:/Projetos/TheFlux/stdlib/StatStdLib) | 8 domains | [`StatStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/StatStdLib/StatStdLib.fdsl) |
| 34 | **`StringStdLib`** | [`stdlib/StringStdLib/`](file:///D:/Projetos/TheFlux/stdlib/StringStdLib) | 8 domains | [`StringStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/StringStdLib/StringStdLib.fdsl) |
| 35 | **`StructStdLib`** | [`stdlib/StructStdLib/`](file:///D:/Projetos/TheFlux/stdlib/StructStdLib) | 4 domains | [`StructStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/StructStdLib/StructStdLib.fdsl) |
| 36 | **`SymbolicStdLib`** | [`stdlib/SymbolicStdLib/`](file:///D:/Projetos/TheFlux/stdlib/SymbolicStdLib) | 9 domains | [`SymbolicStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/SymbolicStdLib/SymbolicStdLib.fdsl) |
| 37 | **`ThreadStdLib`** | [`stdlib/ThreadStdLib/`](file:///D:/Projetos/TheFlux/stdlib/ThreadStdLib) | 4 domains | [`ThreadStdLib.fdsl`](file:///D:/Projetos/TheFlux/stdlib/ThreadStdLib/ThreadStdLib.fdsl) |
| **Total** | **37 Libraries** | **37 Modular Folders** | **266 Cohesive Domains** | **303 FDSL Files (2,466 ops)** |
