#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xAC: i64.extend_i32_s
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i64.extend_i32_s
#L Algoritmo Complementar: Signed Offset Widen 64-bit
#L ==============================================================================

use Was1Intrinsics

function (widenSignedDelta) (as int64: d) as int64 { emit(nice, was1I64ExtendI32S(d) * 1000000000, "ok") }

program (Op0xACI64ExtendI32S) {
      print("=== Opcode 0xAC: i64.extend_i32_s (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = -50
      mut as int64: obt_dir = was1I64ExtendI32S(-50)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = -7000000000
      mut as int64: obt_alg = widenSignedDelta(-7)
      print("Algoritmo (Signed Offset Widen 64-bit) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
