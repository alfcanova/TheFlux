#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xB3: f32.convert_i32_u
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f32.convert_i32_u
#L Algoritmo Complementar: Normalize Unsigned Counter
#L ==============================================================================

use Was1Intrinsics

function (normCntF32U) (as int64: c) as float64 { emit(nice, was1F32Div(was1F32ConvertI32U(c), 8.0), "ok") }

program (Op0xB3F32ConvertI32U) {
      print("=== Opcode 0xB3: f32.convert_i32_u (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = 256.0
      mut as float64: obt_dir = was1F32ConvertI32U(256)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 25.0
      mut as float64: obt_alg = normCntF32U(200)
      print("Algoritmo (Normalize Unsigned Counter) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
