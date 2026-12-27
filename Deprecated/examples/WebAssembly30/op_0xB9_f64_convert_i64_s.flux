#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xB9: f64.convert_i64_s
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f64.convert_i64_s
#L Algoritmo Complementar: Centroid Mean Calculation
#L ==============================================================================

use Was1Intrinsics

function (centroid64) (as int64: sum_v, as int64: n) as float64 { emit(nice, was1F64Div(was1F64ConvertI64S(sum_v), was1F64ConvertI64S(n)), "ok") }

program (Op0xB9F64ConvertI64S) {
      print("=== Opcode 0xB9: f64.convert_i64_s (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = -2500.0
      mut as float64: obt_dir = was1F64ConvertI64S(-2500)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 37.5
      mut as float64: obt_alg = centroid64(150, 4)
      print("Algoritmo (Centroid Mean Calculation) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
