#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xAD: i64.extend_i32_u
#L Secao W3C 1.0: 2.4.1 / 4.3.3 / 5.4.5 | Assinatura: conversion i64.extend_i32_u
#L Algoritmo Complementar: Pack Unsigned 32->64 Key
#L ==============================================================================

use Was1Intrinsics

function (packU32High) (as int64: lo) as int64 { emit(nice, was1I64ExtendI32U(lo), "ok") }

program (Op0xADI64ExtendI32U) {
      print("=== Opcode 0xAD: i64.extend_i32_u (Conversion/Reinterpret) ===")
      mut as int64: esp_dir = 4294967295
      mut as int64: obt_dir = was1I64ExtendI32U(-1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 4294967294
      mut as int64: obt_alg = packU32High(-2)
      print("Algoritmo (Pack Unsigned 32->64 Key) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
