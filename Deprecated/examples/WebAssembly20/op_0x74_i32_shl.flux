#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x74: i32.shl
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: ZigZag Signed Encode Step
#L ==============================================================================

use Was1Intrinsics

function (zigzagEncode32) (as int64: n) as int64 {
      emit(nice, was1I32Xor(was1I32Shl(n, 1), was1I32ShrS(n, 31)), "ok")
}

program (Op0x74I32Shl) {
      print("=== Opcode 0x74: i32.shl (Integer ALU) ===")
      mut as int64: esp_dir = 208
      mut as int64: obt_dir = was1I32Shl(13, 4)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 9
      mut as int64: obt_alg = zigzagEncode32(-5)
      print("Algoritmo (ZigZag Signed Encode Step) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
