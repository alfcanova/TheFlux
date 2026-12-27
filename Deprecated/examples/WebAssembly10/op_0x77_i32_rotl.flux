#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x77: i32.rotl
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: MurmurHash3 32-bit Mixer Step
#L ==============================================================================

use Was1Intrinsics

function (murmurRotlMix) (as int64: h, as int64: k) as int64 {
      mut as int64: m = was1I32Mul(k, 1597334677)
      mut as int64: r = was1I32Rotl(m, 15)
      emit(nice, was1I32Xor(h, r), "ok")
}

program (Op0x77I32Rotl) {
      print("=== Opcode 0x77: i32.rotl (Integer ALU) ===")
      mut as int64: esp_dir = 878082066
      mut as int64: obt_dir = was1I32Rotl(305419896, 8)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = -536228550
      mut as int64: obt_alg = murmurRotlMix(0, 7)
      print("Algoritmo (MurmurHash3 32-bit Mixer Step) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
