#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x72: i32.or
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Bloom Filter Set-Bit Union
#L ==============================================================================

use Was1Intrinsics

function (bloomInsertPair) (as int64: b1, as int64: b2) as int64 {
      emit(nice, was1I32Or(1 << (b1 & 31), 1 << (b2 & 31)), "ok")
}

program (Op0x72I32Or) {
      print("=== Opcode 0x72: i32.or (Integer ALU) ===")
      mut as int64: esp_dir = 255
      mut as int64: obt_dir = was1I32Or(240, 15)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 136
      mut as int64: obt_alg = bloomInsertPair(3, 7)
      print("Algoritmo (Bloom Filter Set-Bit Union) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
