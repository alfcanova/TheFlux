#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xA8: i32.trunc_f32_s
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i32.trunc_f32_s
#L Algoritmo Complementar: Spatial Grid Cell X
#L ==============================================================================

use Was1Intrinsics

function (gridCellX32) (as float64: x) as int64 { emit(nice, was1I32TruncF32S(x), "ok") }

program (Op0xA8I32TruncF32S) {
      print("=== Opcode 0xA8: i32.trunc_f32_s (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = -42
      mut as int64: obt_dir = was1I32TruncF32S(-42.75)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 15
      mut as int64: obt_alg = gridCellX32(15.875)
      print("Algoritmo (Spatial Grid Cell X) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
