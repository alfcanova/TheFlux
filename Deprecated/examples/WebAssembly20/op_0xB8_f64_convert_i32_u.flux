#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xB8: f64.convert_i32_u
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f64.convert_i32_u
#L Algoritmo Complementar: Unsigned Pixel Energy f64
#L ==============================================================================

use Was1Intrinsics

function (energyU32) (as int64: u) as float64 { emit(nice, was1F64ConvertI32U(u) * 0.25, "ok") }

program (Op0xB8F64ConvertI32U) {
      print("=== Opcode 0xB8: f64.convert_i32_u (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = 4096.0
      mut as float64: obt_dir = was1F64ConvertI32U(4096)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 250.0
      mut as float64: obt_alg = energyU32(1000)
      print("Algoritmo (Unsigned Pixel Energy f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
