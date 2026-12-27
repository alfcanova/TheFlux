#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xD6: br_on_non_null
#L Categoria: Typed References Control Flow W3C 3.0 | Algoritmo: Atalho em Cache de Vizinhos A* Nao Nulos (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xD6BrOnNonNull) {
      print("=== Opcode 0xD6: br_on_non_null ===")

      #L [1] Conferencia direta do opcode br_on_non_null
      mut as int64: n = was3GcStructNewNode(1, 55)
      mut as int64: obt_dir = was3RefBrOnNonNullVal(n, -1) * 100 + was3RefBrOnNonNullVal(was3RefNull(), 77)
      mut as int64: esp_dir = 5577
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Atalho em Cache de Vizinhos A* Nao Nulos (path)
      mut as int64: nb1 = was3GcStructNewNode(1, 28)
      mut as int64: nb2 = was3GcStructNewNode(1, 14)
      mut as list of data: cache = [0, nb1, 0, nb2]
      mut as int64: best = 999
      mut as int64: k = 1
      infinite {
            route {
                  k > 4 ==> { break }
                  _ ==> {
                        mut as int64: cost = was3RefBrOnNonNullVal(cache[k] as int64, 999)
                        route { cost < best ==> { best = cost } _ ==> {} }
                        k = k + 1
                  }
            }
      }
      mut as int64: obt_alg = best
      mut as int64: esp_alg = 14
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Neighbor Cache Shortcut) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
