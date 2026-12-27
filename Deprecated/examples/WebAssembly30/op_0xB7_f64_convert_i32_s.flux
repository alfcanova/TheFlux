#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xB7: f64.convert_i32_s
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f64.convert_i32_s
#L Algoritmo Complementar: Probability Score Normalize
#L ==============================================================================

use Was1Intrinsics

function (probF64S) (as int64: c) as float64 { emit(nice, was1F64ConvertI32S(c) * 0.125, "ok") }

program (Op0xB7F64ConvertI32S) {
      print("=== Opcode 0xB7: f64.convert_i32_s (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = -75.0
      mut as float64: obt_dir = was1F64ConvertI32S(-75)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = -2.0
      mut as float64: obt_alg = probF64S(-16)
      print("Algoritmo (Probability Score Normalize) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
