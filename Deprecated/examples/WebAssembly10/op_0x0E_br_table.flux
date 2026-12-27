#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x0E: br_table
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: [i32] -> jump table
#L Algoritmo Complementar: DFA State Dispatch
#L ==============================================================================

use Was1Intrinsics

function (dfaRouteScore) (as list of data: tokens) as int64 {
      mut as int64: acc = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(tokens)
      infinite {
            route {
                  i > n ==> { break }
                  _ ==> { acc = acc + was1BrTableClassify(tokens[i] as int64); i = i + 1 }
            }
      }
      emit(nice, acc, "ok")
}

program (Op0x0EBrTable) {
      print("=== Opcode 0x0E: br_table (Jump Table Dispatch) ===")
      mut as int64: esp_dir = 300
      mut as int64: obt_dir = was1BrTableClassify(2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as list of data: cmds = [0, 1, 2, 9]
      mut as int64: esp_alg = 1599
      mut as int64: obt_alg = dfaRouteScore(cmds)
      print("Algoritmo (DFA Multi-Way Router) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
