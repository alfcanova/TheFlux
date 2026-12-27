#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x4C: i32.le_s
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Binary Lower-Bound Count
#L ==============================================================================

use Was1Intrinsics

function (countLeS32) (as list of data: xs, as int64: lim) as int64 {
      mut as int64: c = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { c = c + was1I32LeS(xs[i] as int64, lim); i = i + 1 } } }
      emit(nice, c, "ok")
}

program (Op0x4CI32LeS) {
      print("=== Opcode 0x4C: i32.le_s (i32 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I32LeS(-3, -3)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 2
      mut as int64: obt_alg = countLeS32([-9, -3, 0, 4], -3)
      print("Algoritmo (Binary Lower-Bound Count) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
