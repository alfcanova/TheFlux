#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xA7: i32.wrap_i64
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i32.wrap_i64
#L Algoritmo Complementar: Unpack Lower-32 Edge Vertex
#L ==============================================================================

use Was1Intrinsics

function (unpackLo32) (as int64: edge) as int64 { emit(nice, was1I32WrapI64(edge), "ok") }

program (Op0xA7I32WrapI64) {
      print("=== Opcode 0xA7: i32.wrap_i64 (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = 42
      mut as int64: obt_dir = was1I32WrapI64(4294967338)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 99
      mut as int64: obt_alg = unpackLo32((17 << 32) | 99)
      print("Algoritmo (Unpack Lower-32 Edge Vertex) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
