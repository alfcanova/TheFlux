#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xBB: f64.promote_f32
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f64.promote_f32
#L Algoritmo Complementar: Precision Widening Pipeline
#L ==============================================================================

use Was1Intrinsics

function (promoteAccum) (as float64: x) as float64 { emit(nice, was1F64PromoteF32(x) + 1.25, "ok") }

program (Op0xBBF64PromoteF32) {
      print("=== Opcode 0xBB: f64.promote_f32 (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = 2.25
      mut as float64: obt_dir = was1F64PromoteF32(2.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 4.75
      mut as float64: obt_alg = promoteAccum(3.5)
      print("Algoritmo (Precision Widening Pipeline) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
