#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xA9: i32.trunc_f32_u
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i32.trunc_f32_u
#L Algoritmo Complementar: Unsigned Pixel Binning
#L ==============================================================================

use Was1Intrinsics

function (binIdxF32U) (as float64: x) as int64 { emit(nice, was1I32TruncF32U(x), "ok") }

program (Op0xA9I32TruncF32U) {
      print("=== Opcode 0xA9: i32.trunc_f32_u (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = 12345
      mut as int64: obt_dir = was1I32TruncF32U(12345.625)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 255
      mut as int64: obt_alg = binIdxF32U(255.75)
      print("Algoritmo (Unsigned Pixel Binning) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
