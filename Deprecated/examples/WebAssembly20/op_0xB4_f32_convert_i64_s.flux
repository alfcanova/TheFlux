#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xB4: f32.convert_i64_s
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f32.convert_i64_s
#L Algoritmo Complementar: Convert Signed Metric f32
#L ==============================================================================

use Was1Intrinsics

function (metricScaleF32) (as int64: n) as float64 { emit(nice, was1F32Mul(was1F32ConvertI64S(n), 0.25), "ok") }

program (Op0xB4F32ConvertI64S) {
      print("=== Opcode 0xB4: f32.convert_i64_s (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = -30.0
      mut as float64: obt_dir = was1F32ConvertI64S(-30)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = -5.0
      mut as float64: obt_alg = metricScaleF32(-20)
      print("Algoritmo (Convert Signed Metric f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
