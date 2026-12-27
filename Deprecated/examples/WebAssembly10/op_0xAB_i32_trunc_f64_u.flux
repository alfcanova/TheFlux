#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xAB: i32.trunc_f64_u
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i32.trunc_f64_u
#L Algoritmo Complementar: Unsigned Color/Hash Key
#L ==============================================================================

use Was1Intrinsics

function (u32BucketFromF64) (as float64: x) as int64 { emit(nice, was1I32TruncF64U(x), "ok") }

program (Op0xABI32TruncF64U) {
      print("=== Opcode 0xAB: i32.trunc_f64_u (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = 3000000000
      mut as int64: obt_dir = was1I32TruncF64U(3000000000.75)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 4294967200
      mut as int64: obt_alg = u32BucketFromF64(4294967200.5)
      print("Algoritmo (Unsigned Color/Hash Key) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
