#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x73: i32.xor
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Parity / XOR Stream Checksum
#L ==============================================================================

use Was1Intrinsics

function (xorChecksum32) (as list of data: xs) as int64 {
      mut as int64: x = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { x = was1I32Xor(x, xs[i] as int64); i = i + 1 } } }
      emit(nice, x, "ok")
}

program (Op0x73I32Xor) {
      print("=== Opcode 0x73: i32.xor (Integer ALU) ===")
      mut as int64: esp_dir = 90
      mut as int64: obt_dir = was1I32Xor(240, 170)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 99
      mut as int64: obt_alg = xorChecksum32([12, 25, 12, 99, 25])
      print("Algoritmo (Parity / XOR Stream Checksum) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
