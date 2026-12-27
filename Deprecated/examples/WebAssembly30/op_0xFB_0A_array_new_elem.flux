#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x0A: array.new_elem
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Tabela de Dispatch de Estrategias Ordenadas (sort/dispatch)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB0AArrayNewElem) {
      print("=== Opcode 0xFB 0x0A: array.new_elem ===")

      #L [1] Conferencia direta do opcode array.new_elem
      mut as int64: fa = was3GcArrNewElem(0, 3)
      mut as int64: obt_dir = was3GcFnArrCall(fa, 0, 9) + was3GcFnArrCall(fa, 1, 9)
      mut as int64: esp_dir = 100
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Tabela de Dispatch de Estrategias Ordenadas (sort/dispatch)
      mut as int64: strat = was3GcArrNewElem(0, 2)
      mut as list of data: sorted_xs = [2, 4, 6]
      mut as int64: obt_alg = 0
      mut as int64: i = 1
      infinite {
            route {
                  i > 3 ==> { break }
                  _ ==> {
                        mut as int64: x = sorted_xs[i] as int64
                        obt_alg = obt_alg + was3GcFnArrCall(strat, 0, x) + was3GcFnArrCall(strat, 1, x)
                        i = i + 1
                  }
            }
      }
      mut as int64: esp_alg = 83
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Ordered Strategy Table) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
