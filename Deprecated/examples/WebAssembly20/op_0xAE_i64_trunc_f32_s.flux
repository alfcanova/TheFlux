#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xAE: i64.trunc_f32_s
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i64.trunc_f32_s
#L Algoritmo Complementar: 64-bit Grid Hash f32
#L ==============================================================================

use Was1Intrinsics

function (hashCellF32) (as float64: x, as float64: y) as int64 { emit(nice, was1I64TruncF32S(x) * 31 + was1I64TruncF32S(y), "ok") }

program (Op0xAEI64TruncF32S) {
      print("=== Opcode 0xAE: i64.trunc_f32_s (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = -99
      mut as int64: obt_dir = was1I64TruncF32S(-99.5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 158
      mut as int64: obt_alg = hashCellF32(5.5, 3.25)
      print("Algoritmo (64-bit Grid Hash f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
