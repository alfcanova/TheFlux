#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x56: i64.gt_u
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i64*] -> [i32]
#L Algoritmo Complementar: 64-bit Unsigned Bloom Score
#L ==============================================================================

use Was1Intrinsics

function (maxU64Choice) (as int64: a, as int64: b) as int64 {
      route { was1I64GtU(a, b) == 1 ==> { emit(nice, 1, "ok") } _ ==> { emit(nice, 2, "ok") } }
}

program (Op0x56I64GtU) {
      print("=== Opcode 0x56: i64.gt_u (i64 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I64GtU(-1, 999)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = maxU64Choice(-5, 1000000)
      print("Algoritmo (64-bit Unsigned Bloom Score) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
