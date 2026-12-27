#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xBF: f64.reinterpret_i64
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f64.reinterpret_i64
#L Algoritmo Complementar: Exponent Construction f64
#L ==============================================================================

use Was1Intrinsics

function (buildPow2F64) (as int64: exp_p) as float64 {
      mut as int64: bits = (1023 + exp_p) << 52
      emit(nice, was1F64ReinterpretI64(bits), "ok")
}

program (Op0xBFF64ReinterpretI64) {
      print("=== Opcode 0xBF: f64.reinterpret_i64 (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = 1.0
      mut as float64: obt_dir = was1F64ReinterpretI64(4607182418800017408)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 16.0
      mut as float64: obt_alg = buildPow2F64(4)
      print("Algoritmo (Exponent Construction f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
