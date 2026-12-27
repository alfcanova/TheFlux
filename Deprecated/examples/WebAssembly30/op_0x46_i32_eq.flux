#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x46: i32.eq
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Linear Probe Hash Match
#L ==============================================================================

use Was1Intrinsics

function (searchIndexEq32) (as list of data: xs, as int64: tgt) as int64 {
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite {
            route {
                  i > n ==> { emit(nice, -1, "ok") }
                  was1I32Eq(xs[i] as int64, tgt) == 1 ==> { emit(nice, i, "ok") }
                  _ ==> { i = i + 1 }
            }
      }
}

program (Op0x46I32Eq) {
      print("=== Opcode 0x46: i32.eq (i32 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I32Eq(42, 42)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 3
      mut as int64: obt_alg = searchIndexEq32([10, 25, 42, 70], 42)
      print("Algoritmo (Linear Probe Hash Match) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
