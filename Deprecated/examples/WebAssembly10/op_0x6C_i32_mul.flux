#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x6C: i32.mul
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: LCG Polynomial Hash
#L ==============================================================================

use Was1Intrinsics

function (polyHash32) (as list of data: xs) as int64 {
      mut as int64: h = 1
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { h = was1I32Add(was1I32Mul(h, 31), xs[i] as int64); i = i + 1 } } }
      emit(nice, h, "ok")
}

program (Op0x6CI32Mul) {
      print("=== Opcode 0x6C: i32.mul (Integer ALU) ===")
      mut as int64: esp_dir = 350
      mut as int64: obt_dir = was1I32Mul(25, 14)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 31811
      mut as int64: obt_alg = polyHash32([2, 3, 5])
      print("Algoritmo (LCG Polynomial Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
