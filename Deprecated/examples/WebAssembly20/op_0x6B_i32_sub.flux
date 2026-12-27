#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x6B: i32.sub
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Delta Difference Encoding
#L ==============================================================================

use Was1Intrinsics

function (deltaChecksum32) (as list of data: xs) as int64 {
      mut as int64: acc = xs[1] as int64
      mut as int64: i = 2
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { acc = acc + was1I32Sub(xs[i] as int64, xs[i - 1] as int64); i = i + 1 } } }
      emit(nice, acc, "ok")
}

program (Op0x6BI32Sub) {
      print("=== Opcode 0x6B: i32.sub (Integer ALU) ===")
      mut as int64: esp_dir = 63
      mut as int64: obt_dir = was1I32Sub(100, 37)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 30
      mut as int64: obt_alg = deltaChecksum32([10, 14, 19, 30])
      print("Algoritmo (Delta Difference Encoding) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
