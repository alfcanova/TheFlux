#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xB1: i64.trunc_f64_u
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i64.trunc_f64_u
#L Algoritmo Complementar: Large Unsigned Hash Bucket
#L ==============================================================================

use Was1Intrinsics

function (largeBucket64U) (as float64: x) as int64 { emit(nice, was1I64TruncF64U(x) % 997, "ok") }

program (Op0xB1I64TruncF64U) {
      print("=== Opcode 0xB1: i64.trunc_f64_u (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = 10000000000
      mut as int64: obt_dir = was1I64TruncF64U(10000000000.75)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 270
      mut as int64: obt_alg = largeBucket64U(10000000000.0)
      print("Algoritmo (Large Unsigned Hash Bucket) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
