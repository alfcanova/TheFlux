#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xB6: f32.demote_f64
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion f32.demote_f64
#L Algoritmo Complementar: Weight Compression f64->f32
#L ==============================================================================

use Was1Intrinsics

function (quantErrF32) (as float64: x) as float64 { emit(nice, x - was1F32DemoteF64(x), "ok") }

program (Op0xB6F32DemoteF64) {
      print("=== Opcode 0xB6: f32.demote_f64 (Conversion/Reinterpret) ===")
      mut as float64: esp_dir = 1.5
      mut as float64: obt_dir = was1F32DemoteF64(1.5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 0.0
      mut as float64: obt_alg = quantErrF32(3.75)
      print("Algoritmo (Weight Compression f64->f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
