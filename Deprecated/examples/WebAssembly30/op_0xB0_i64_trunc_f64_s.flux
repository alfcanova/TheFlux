#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xB0: i64.trunc_f64_s
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i64.trunc_f64_s
#L Algoritmo Complementar: 64-bit Signed Grid Key
#L ==============================================================================

use Was1Intrinsics

function (gridHash64S) (as float64: x) as int64 { emit(nice, was1I64TruncF64S(x), "ok") }

program (Op0xB0I64TruncF64S) {
      print("=== Opcode 0xB0: i64.trunc_f64_s (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = -98765
      mut as int64: obt_dir = was1I64TruncF64S(-98765.875)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = -5000000000
      mut as int64: obt_alg = gridHash64S(-5000000000.5)
      print("Algoritmo (64-bit Signed Grid Key) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
