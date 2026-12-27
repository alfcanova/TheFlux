#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xBC: i32.reinterpret_f32
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i32.reinterpret_f32
#L Algoritmo Complementar: Fast Inverse Sqrt Initial Seed
#L ==============================================================================

use Was1Intrinsics

function (fastInvSqrtSeed) (as float64: x) as int64 {
      mut as int64: bx = was1I32ReinterpretF32(x)
      emit(nice, 1597463007 - (bx >> 1), "ok")
}

program (Op0xBCI32ReinterpretF32) {
      print("=== Opcode 0xBC: i32.reinterpret_f32 (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = 1065353216
      mut as int64: obt_dir = was1I32ReinterpretF32(1.0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1064786399
      mut as int64: obt_alg = fastInvSqrtSeed(1.0)
      print("Algoritmo (Fast Inverse Sqrt Initial Seed) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
