#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x0F: return
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: [t*] -> return
#L Algoritmo Complementar: Early-Exit Linear Search
#L ==============================================================================

use Was1Intrinsics

function (linearSearchReturn) (as list of data: xs, as int64: target) as int64 {
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite {
            route {
                  i > n ==> { emit(nice, -1, "ok") }
                  (xs[i] as int64) == target ==> { emit(nice, i, "ok") }
                  _ ==> { i = i + 1 }
            }
      }
}

program (Op0x0FReturn) {
      mut as list of data: hay = [11, 22, 33, 44, 55]
      print("=== Opcode 0x0F: return (Early Return) ===")
      mut as int64: esp_dir = 3
      mut as int64: obt_dir = linearSearchReturn(hay, 33)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = -1
      mut as int64: obt_alg = linearSearchReturn(hay, 99)
      print("Algoritmo (Sentinel Search Miss) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
