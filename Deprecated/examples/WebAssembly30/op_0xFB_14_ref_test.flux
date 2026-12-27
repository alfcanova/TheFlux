#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x14: ref.test
#L Categoria: Wasm GC Type Casting W3C 3.0 | Algoritmo: Classificador Polimorfico de Subtipos AST/Grafo via ref.test (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB14RefTest) {
      print("=== Opcode 0xFB 0x14: ref.test ===")

      #L [1] Conferencia direta do opcode ref.test
      mut as int64: p = was3GcStructNewPath(1, 50, -3, 12)
      mut as int64: obt_dir = was3GcRefTest(p, 0) * 1000 + was3GcRefTest(p, 1) * 100 + was3GcRefTest(p, 2) * 10 + was3GcRefTest(was3RefNull(), 0)
      mut as int64: esp_dir = 1100
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Classificador Polimorfico de Subtipos AST/Grafo via ref.test (search)
      mut as int64: n0 = was3GcStructNewNode(1, 10)
      mut as int64: p1 = was3GcStructNewPath(2, 25, 1, 2)
      mut as int64: h1 = was3GcStructNewHash(3, 40, 999, 0)
      mut as int64: i1 = was3GcRefI31(7)
      mut as list of data: ast = [n0, p1, h1, i1, 0]
      mut as int64: sum_nodes = 0
      mut as int64: k = 1
      infinite {
            route {
                  k > 5 ==> { break }
                  _ ==> {
                        mut as int64: h = ast[k] as int64
                        route {
                              was3GcRefTest(h, 0) == 1 ==> { sum_nodes = sum_nodes + was3GcStructGet(h, 1) }
                              _ ==> {}
                        }
                        k = k + 1
                  }
            }
      }
      mut as int64: obt_alg = sum_nodes
      mut as int64: esp_alg = 75
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Polymorphic AST Classifier) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
