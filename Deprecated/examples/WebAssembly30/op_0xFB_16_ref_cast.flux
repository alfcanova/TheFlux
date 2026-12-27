#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x16: ref.cast
#L Categoria: Wasm GC Type Casting W3C 3.0 | Algoritmo: Despacho Especializado de No Ponderado via ref.cast (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB16RefCast) {
      print("=== Opcode 0xFB 0x16: ref.cast ===")

      #L [1] Conferencia direta do opcode ref.cast
      mut as int64: p = was3GcStructNewPath(1, 77, -1, 5)
      mut as int64: h = was3GcStructNewHash(2, 10, 400, 0)
      mut as int64: obt_dir = was3GcRefCastGet(p, 1) + was3GcRefCastGet(h, 2)
      mut as int64: esp_dir = 477
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Despacho Especializado de No Ponderado via ref.cast (path)
      mut as int64: a = was3GcStructNewNode(1, 15)
      mut as int64: b = was3GcStructNewPath(2, 35, 0, 0)
      mut as int64: c = was3GcStructNewHash(3, 5, 120, 0)
      mut as list of data: segs = [a, b, c]
      mut as int64: total = 0
      mut as int64: k = 1
      infinite {
            route {
                  k > 3 ==> { break }
                  _ ==> {
                        mut as int64: r = segs[k] as int64
                        route {
                              was3GcRefTest(r, 1) == 1 ==> { total = total + was3GcRefCastGet(r, 1) * 2 }
                              was3GcRefTest(r, 2) == 1 ==> { total = total + was3GcRefCastGet(r, 2) }
                              _ ==> { total = total + was3GcRefCastGet(r, 0) }
                        }
                        k = k + 1
                  }
            }
      }
      mut as int64: obt_alg = total
      mut as int64: esp_alg = 205
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Typed Downcast Dispatch) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
