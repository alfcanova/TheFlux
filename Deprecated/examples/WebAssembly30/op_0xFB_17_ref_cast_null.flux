#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x17: ref.cast_null
#L Categoria: Wasm GC Type Casting W3C 3.0 | Algoritmo: Extracao Segura de Payload Opcional em Cache Hash (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB17RefCastNull) {
      print("=== Opcode 0xFB 0x17: ref.cast_null ===")

      #L [1] Conferencia direta do opcode ref.cast_null
      mut as int64: n = was3GcStructNewNode(1, 77)
      mut as int64: obt_dir = was3GcRefCastNullOk(n, 0) + was3GcRefCastNullOk(was3RefNull(), 0)
      mut as int64: esp_dir = 76
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Extracao Segura de Payload Opcional em Cache Hash (hash)
      mut as int64: h1 = was3GcStructNewHash(1, 5, 250, 0)
      mut as int64: h2 = was3GcStructNewHash(1, 5, 350, 0)
      mut as list of data: buckets = [0, h1, 0, h2]
      mut as int64: sum = 0
      mut as int64: i = 1
      infinite {
            route {
                  i > 4 ==> { break }
                  _ ==> {
                        mut as int64: v = was3GcRefCastNullOk(buckets[i] as int64, 1)
                        route { v >= 0 ==> { sum = sum + v } _ ==> {} }
                        i = i + 1
                  }
            }
      }
      mut as int64: obt_alg = sum
      mut as int64: esp_alg = 600
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Nullable Cast Cache) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
