#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xB2: f32.convert_i32_s
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f32.convert_i32_s
#L Algoritmo Complementar: Normalize Histogram Weight
#L ==============================================================================

use Was1Intrinsics

function (normHistF32S) (as int64: count) as float64 { emit(nice, was1F32Div(was1F32ConvertI32S(count), 4.0), "ok") }

program (Op0xB2F32ConvertI32S) {
      print("=== Opcode 0xB2: f32.convert_i32_s (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = -12.0
      mut as float64: obt_dir = was1F32ConvertI32S(-12)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = -2.5
      mut as float64: obt_alg = normHistF32S(-10)
      print("Algoritmo (Normalize Histogram Weight) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
