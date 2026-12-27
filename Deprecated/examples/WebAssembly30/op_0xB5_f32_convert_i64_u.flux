#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xB5: f32.convert_i64_u
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f32.convert_i64_u
#L Algoritmo Complementar: Convert Unsigned Energy f32
#L ==============================================================================

use Was1Intrinsics

function (scaleU64F32) (as int64: n) as float64 { emit(nice, was1F32Div(was1F32ConvertI64U(n), 16.0), "ok") }

program (Op0xB5F32ConvertI64U) {
      print("=== Opcode 0xB5: f32.convert_i64_u (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = 512.0
      mut as float64: obt_dir = was1F32ConvertI64U(512)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 64.0
      mut as float64: obt_alg = scaleU64F32(1024)
      print("Algoritmo (Convert Unsigned Energy f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
