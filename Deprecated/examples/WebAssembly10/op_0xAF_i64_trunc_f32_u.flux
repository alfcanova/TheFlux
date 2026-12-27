#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xAF: i64.trunc_f32_u
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i64.trunc_f32_u
#L Algoritmo Complementar: Unsigned Score Bin f32
#L ==============================================================================

use Was1Intrinsics

function (scoreBinF32) (as float64: s) as int64 { emit(nice, was1I64TruncF32U(s), "ok") }

program (Op0xAFI64TruncF32U) {
      print("=== Opcode 0xAF: i64.trunc_f32_u (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = 8000
      mut as int64: obt_dir = was1I64TruncF32U(8000.75)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 65536
      mut as int64: obt_alg = scoreBinF32(65536.25)
      print("Algoritmo (Unsigned Score Bin f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
