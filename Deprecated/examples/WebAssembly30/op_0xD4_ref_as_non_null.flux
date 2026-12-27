#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xD4: ref.as_non_null
#L Categoria: Typed References W3C 3.0 | Algoritmo: Navegacao Segura em Lista Encadeada Nao Nula (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xD4RefAsNonNull) {
      print("=== Opcode 0xD4: ref.as_non_null ===")

      #L [1] Conferencia direta do opcode ref.as_non_null
      mut as int64: n = was3GcStructNewNode(1, 91)
      mut as int64: obt_dir = was3RefAsNonNullVal(n)
      mut as int64: esp_dir = 91
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Navegacao Segura em Lista Encadeada Nao Nula (search)
      mut as int64: h3 = was3GcStructNewHash(3, 75, 30, 0)
      mut as int64: h2 = was3GcStructNewHash(2, 44, 20, h3)
      mut as int64: h1 = was3GcStructNewHash(1, 91, 10, h2)
      mut as int64: cur = h1
      mut as int64: sum = 0
      infinite {
            route {
                  cur == 0 ==> { break }
                  _ ==> {
                        sum = sum + was3RefAsNonNullVal(cur)
                        cur = was3GcStructGet(cur, 3)
                  }
            }
      }
      mut as int64: obt_alg = sum
      mut as int64: esp_alg = 210
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Non-Null Chain Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
