#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xBD: i64.reinterpret_f64
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i64.reinterpret_f64
#L Algoritmo Complementar: Radix Float-Sort Key Encode
#L ==============================================================================

use Was1Intrinsics

function (radixFloatKey64) (as float64: x) as int64 {
      mut as int64: bits = was1I64ReinterpretF64(x)
      emit(nice, bits ^ ((-9223372036854775807) - 1), "ok")
}

program (Op0xBDI64ReinterpretF64) {
      print("=== Opcode 0xBD: i64.reinterpret_f64 (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = 4607182418800017408
      mut as int64: obt_dir = was1I64ReinterpretF64(1.0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = -4616189618054758400
      mut as int64: obt_alg = radixFloatKey64(1.0)
      print("Algoritmo (Radix Float-Sort Key Encode) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
