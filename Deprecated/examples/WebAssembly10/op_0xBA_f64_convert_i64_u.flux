#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xBA: f64.convert_i64_u
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f64.convert_i64_u
#L Algoritmo Complementar: Unsigned Histogram Scale
#L ==============================================================================

use Was1Intrinsics

function (histScale64U) (as int64: cnt) as float64 { emit(nice, was1F64ConvertI64U(cnt) * 0.5, "ok") }

program (Op0xBAF64ConvertI64U) {
      print("=== Opcode 0xBA: f64.convert_i64_u (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = 100000.0
      mut as float64: obt_dir = was1F64ConvertI64U(100000)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 250.0
      mut as float64: obt_alg = histScale64U(500)
      print("Algoritmo (Unsigned Histogram Scale) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
