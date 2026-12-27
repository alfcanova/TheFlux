#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x02: block
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: [blocktype] instr* end
#L Algoritmo Complementar: Bounded Accumulation Search
#L ==============================================================================

use Was1Intrinsics

function (clampedPrefixSum) (as list of data: xs, as int64: cap) as int64 {
      mut as int64: s = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite {
            route {
                  i > n ==> { break }
                  _ ==> {
                        s = was1BlockClamp(s + (xs[i] as int64), cap)
                        i = i + 1
                  }
            }
      }
      emit(nice, s, "ok")
}

program (Op0x02Block) {
      print("=== Opcode 0x02: block (Structured Block) ===")
      mut as int64: esp_dir = 30
      mut as int64: obt_dir = was1BlockClamp(50, 30)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as list of data: vals = [12, 15, 20, 9]
      mut as int64: esp_alg = 35
      mut as int64: obt_alg = clampedPrefixSum(vals, 35)
      print("Algoritmo (Bounded Early-Exit Sum) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
