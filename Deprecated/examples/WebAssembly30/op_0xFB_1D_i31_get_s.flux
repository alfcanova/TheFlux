#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x1D: i31.get_s
#L Categoria: Wasm GC Unboxed Ints W3C 3.0 | Algoritmo: Busca Binaria de Deltas Assinados em i31ref (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB1DI31GetS) {
      print("=== Opcode 0xFB 0x1D: i31.get_s ===")

      #L [1] Conferencia direta do opcode i31.get_s
      mut as int64: r = was3GcRefI31(-2048)
      mut as int64: obt_dir = was3GcI31GetS(r)
      mut as int64: esp_dir = -2048
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Busca Binaria de Deltas Assinados em i31ref (search)
      mut as int64: deltas = was3GcArrNewDefault(3, 6)
      mut as list of data: ds = [-50, -18, -4, 0, 12, 31]
      mut as int64: k = 1
      infinite { route { k > 6 ==> { break } _ ==> { mut as int64: _w = was3GcArrSet(deltas, k - 1, was3GcRefI31(ds[k] as int64)); k = k + 1 } } }
      mut as int64: lo = 0
      mut as int64: hi = 5
      mut as int64: found = -1
      infinite {
            route {
                  lo > hi ==> { break }
                  _ ==> {
                        mut as int64: mid = (lo + hi) /i 2
                        mut as int64: v = was3GcI31GetS(was3GcArrGet(deltas, mid))
                        route { v == -18 ==> { found = mid; break } v < -18 ==> { lo = mid + 1 } _ ==> { hi = mid - 1 } }
                  }
            }
      }
      mut as int64: obt_alg = found * 100 + was3GcI31GetS(was3GcArrGet(deltas, 0))
      mut as int64: esp_alg = 50
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Signed i31 Binary Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
