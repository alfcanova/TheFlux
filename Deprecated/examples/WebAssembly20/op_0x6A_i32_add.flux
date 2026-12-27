#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x6A: i32.add
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Kadane Max Subarray Sum
#L ==============================================================================

use Was1Intrinsics

function (kadaneMax32) (as list of data: xs) as int64 {
      mut as int64: best = xs[1] as int64
      mut as int64: cur = xs[1] as int64
      mut as int64: i = 2
      mut as int64: n = stdCollectionLength(xs)
      infinite {
            route {
                  i > n ==> { break }
                  _ ==> {
                        mut as int64: s = was1I32Add(cur, xs[i] as int64)
                        route { (xs[i] as int64) > s ==> { cur = xs[i] as int64 } _ ==> { cur = s } }
                        route { cur > best ==> { best = cur } _ ==> {} }
                        i = i + 1
                  }
            }
      }
      emit(nice, best, "ok")
}

program (Op0x6AI32Add) {
      print("=== Opcode 0x6A: i32.add (Integer ALU) ===")
      mut as int64: esp_dir = 155
      mut as int64: obt_dir = was1I32Add(120, 35)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 11
      mut as int64: obt_alg = kadaneMax32([-2, 3, 5, -1, 4, -8])
      print("Algoritmo (Kadane Max Subarray Sum) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
