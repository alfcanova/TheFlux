# Deprecated — Estruturas Marcadas para Remoção Futura

> **Status:** Depreciado / Agendado para remoção futura  
> **Data:** 2026-12-26

As pastas abaixo foram movidas para `Deprecated/` por não fazerem parte do compilador, da `stdlib` ativa nem das suítes de conformidade (`00_compliance_wast.py`, `01_compliance_all.py`, `02_compliance_wasmer.py`):

- **`Deprecated/examples/WebAssembly10/`**, **`WebAssembly20/`**, **`WebAssembly30/`**
  - Exemplos e testes de opcodes baseados em funções emuladas em Flux (`Was*Intrinsics`), substituídos na validação normativa oficial pela suíte W3C `.wast` (`examples/00_compliance_wast.py`).
- **`Deprecated/stdlib/Was1/`**, **`Was2/`**, **`Was3/`**
- **`Deprecated/stdlib/Was1Intrinsics/`**, **`Was2Intrinsics/`**, **`Was3Intrinsics/`**
  - Módulos utilizados exclusivamente pelos exemplos acima; sem referências em `src/`, no restante de `stdlib/` ou em `examples/{Canon,NumericalRecipes,ScientificAlgorithms}/`.
- **`Deprecated/runtime/`** (`src/`, `fvm/`, `include/`, `tests/test_libfluxrt.c`, `flux_service*.c/.h`, `flux_input.c`, `flux_errors.h`)
  - Antigos fontes, cabeçalhos e motor FVM v2 em C substituídos integralmente pelo workspace Rust em `runtime/crates/` (`fluxrt`, `fluxvm`, `fluxrt-abi-tests`).
