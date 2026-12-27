#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x19: br_on_cast_fail
#L Categoria: Wasm GC Control Flow W3C 3.0 | Algoritmo: Guarda Rapida de Subtipo Hash com Desvio em Falha (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB19BrOnCastFail) {
      print("=== Opcode 0xFB 0x19: br_on_cast_fail ===")

      #L [1] Conferencia direta do opcode br_on_cast_fail
      mut as int64: h = was3GcStructNewHash(1, 5, 12345, 0)
      mut as int64: p = was3GcStructNewPath(1, 88, 0, 0)
      mut as int64: obt_dir = was3GcBrOnCastFailFallback(h, -9) + was3GcBrOnCastFailFallback(p, -9)
      mut as int64: esp_dir = 12336
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Guarda Rapida de Subtipo Hash com Desvio em Falha (hash)
      mut as int64: h1 = was3GcStructNewHash(1, 0, 500, 0)
      mut as int64: h2 = was3GcStructNewHash(1, 0, 700, 0)
      mut as int64: n1 = was3GcStructNewNode(1, 99)
      mut as list of data: slots = [n1, h1, 0, h2]
      mut as int64: sum = 0
      mut as int64: k = 1
      infinite {
            route {
                  k > 4 ==> { break }
                  _ ==> { sum = sum + was3GcBrOnCastFailFallback(slots[k] as int64, 1); k = k + 1 }
            }
      }
      mut as int64: obt_alg = sum
      mut as int64: esp_alg = 1202
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Subtype Guard Fast-Fail) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
