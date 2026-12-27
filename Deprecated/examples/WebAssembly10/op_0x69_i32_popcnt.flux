#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x69: i32.popcnt
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Hamming Distance & Bloom Count
#L ==============================================================================

use Was1Intrinsics

function (hammingDist32) (as int64: a, as int64: b) as int64 {
      emit(nice, was1I32Popcnt(was1I32Xor(a, b)), "ok")
}

program (Op0x69I32Popcnt) {
      print("=== Opcode 0x69: i32.popcnt (Integer ALU) ===")
      mut as int64: esp_dir = 16
      mut as int64: obt_dir = was1I32Popcnt(4042302885)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 4
      mut as int64: obt_alg = hammingDist32(170, 240)
      print("Algoritmo (Hamming Distance & Bloom Count) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
