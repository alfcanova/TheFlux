#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xBE: f32.reinterpret_i32
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f32.reinterpret_i32
#L Algoritmo Complementar: Exponent Construction f32
#L ==============================================================================

use Was1Intrinsics

function (buildPow2F32) (as int64: exp_p) as float64 {
      mut as int64: bits = (127 + exp_p) << 23
      emit(nice, was1F32ReinterpretI32(bits), "ok")
}

program (Op0xBEF32ReinterpretI32) {
      print("=== Opcode 0xBE: f32.reinterpret_i32 (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = 2.0
      mut as float64: obt_dir = was1F32ReinterpretI32(1073741824)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 8.0
      mut as float64: obt_alg = buildPow2F32(3)
      print("Algoritmo (Exponent Construction f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
