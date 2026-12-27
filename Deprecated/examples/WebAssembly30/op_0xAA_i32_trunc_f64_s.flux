#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xAA: i32.trunc_f64_s
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i32.trunc_f64_s
#L Algoritmo Complementar: Coordinate Quantizer
#L ==============================================================================

use Was1Intrinsics

function (quantizeCoordS) (as float64: p) as int64 { emit(nice, was1I32TruncF64S(p), "ok") }

program (Op0xAAI32TruncF64S) {
      print("=== Opcode 0xAA: i32.trunc_f64_s (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = -9876
      mut as int64: obt_dir = was1I32TruncF64S(-9876.875)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = -120
      mut as int64: obt_alg = quantizeCoordS(-120.5)
      print("Algoritmo (Coordinate Quantizer) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
