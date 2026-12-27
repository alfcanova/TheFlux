#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xD5: br_on_null
#L Categoria: Typed References Control Flow W3C 3.0 | Algoritmo: Lookup em Bucket Encadeado com Corte em Null (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xD5BrOnNull) {
      print("=== Opcode 0xD5: br_on_null ===")

      #L [1] Conferencia direta do opcode br_on_null
      mut as int64: n = was3GcStructNewNode(1, 55)
      mut as int64: obt_dir = was3RefBrOnNullOrDef(was3RefNull(), 99) * 100 + was3RefBrOnNullOrDef(n, 99)
      mut as int64: esp_dir = 9955
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Lookup em Bucket Encadeado com Corte em Null (hash)
      mut as int64: tail = was3GcStructNewHash(1, 35, 303, 0)
      mut as int64: mid = was3GcStructNewHash(1, 25, 202, tail)
      mut as int64: head = was3GcStructNewHash(1, 15, 101, mid)
      mut as int64: cur = head
      mut as int64: sum = 0
      mut as int64: i = 1
      infinite {
            route {
                  i > 5 ==> { break }
                  _ ==> {
                        mut as int64: w = was3RefBrOnNullOrDef(cur, -1)
                        route {
                              w < 0 ==> { break }
                              _ ==> { sum = sum + w; cur = was3GcStructGet(cur, 3) }
                        }
                        i = i + 1
                  }
            }
      }
      mut as int64: obt_alg = sum
      mut as int64: esp_alg = 75
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Hash Bucket Null-Stop) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
