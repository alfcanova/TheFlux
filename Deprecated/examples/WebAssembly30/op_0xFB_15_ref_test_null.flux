#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x15: ref.test_null
#L Categoria: Wasm GC Type Casting W3C 3.0 | Algoritmo: Filtro Null-Safe em Lista Heterogenea via ref.test null (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB15RefTestNull) {
      print("=== Opcode 0xFB 0x15: ref.test_null ===")

      #L [1] Conferencia direta do opcode ref.test_null
      mut as int64: p = was3GcStructNewPath(1, 50, -3, 12)
      mut as int64: obt_dir = was3GcRefTestNull(was3RefNull(), 0) * 100 + was3GcRefTestNull(p, 1) * 10 + was3GcRefTestNull(p, 2)
      mut as int64: esp_dir = 110
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Filtro Null-Safe em Lista Heterogenea via ref.test null (search)
      mut as int64: p1 = was3GcStructNewPath(1, 10, 0, 0)
      mut as int64: h1 = was3GcStructNewHash(2, 20, 5, 0)
      mut as int64: iv = was3GcRefI31(9)
      mut as list of data: xs = [0, p1, iv, 0, h1]
      mut as int64: cnt = 0
      mut as int64: i = 1
      infinite {
            route {
                  i > 5 ==> { break }
                  _ ==> {
                        cnt = cnt + was3GcRefTestNull(xs[i] as int64, 0)
                        i = i + 1
                  }
            }
      }
      mut as int64: obt_alg = cnt
      mut as int64: esp_alg = 4
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Null-Safe GC Filter) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
