#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x47: i32.ne
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Run-Length Unique Transitions
#L ==============================================================================

use Was1Intrinsics

function (countTransitions32) (as list of data: xs) as int64 {
      mut as int64: c = 1
      mut as int64: i = 2
      mut as int64: n = stdCollectionLength(xs)
      infinite {
            route {
                  i > n ==> { break }
                  _ ==> { c = c + was1I32Ne(xs[i - 1] as int64, xs[i] as int64); i = i + 1 }
            }
      }
      emit(nice, c, "ok")
}

program (Op0x47I32Ne) {
      print("=== Opcode 0x47: i32.ne (i32 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I32Ne(10, 20)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 3
      mut as int64: obt_alg = countTransitions32([5, 5, 8, 8, 8, 2])
      print("Algoritmo (Run-Length Unique Transitions) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
