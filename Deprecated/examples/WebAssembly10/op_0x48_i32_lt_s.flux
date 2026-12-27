#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x48: i32.lt_s
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Insertion-Check Signed Minimum
#L ==============================================================================

use Was1Intrinsics

function (minSigned32) (as list of data: xs) as int64 {
      mut as int64: m = xs[1] as int64
      mut as int64: i = 2
      mut as int64: n = stdCollectionLength(xs)
      infinite {
            route {
                  i > n ==> { break }
                  _ ==> { route { was1I32LtS(xs[i] as int64, m) == 1 ==> { m = xs[i] as int64 } _ ==> {} }; i = i + 1 }
            }
      }
      emit(nice, m, "ok")
}

program (Op0x48I32LtS) {
      print("=== Opcode 0x48: i32.lt_s (i32 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I32LtS(-10, 5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = -30
      mut as int64: obt_alg = minSigned32([12, -30, 5, -7])
      print("Algoritmo (Insertion-Check Signed Minimum) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
