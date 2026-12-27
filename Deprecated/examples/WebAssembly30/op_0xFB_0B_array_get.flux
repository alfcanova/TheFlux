#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x0B: array.get
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Busca Binaria em Array GC Ordenado (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB0BArrayGet) {
      print("=== Opcode 0xFB 0x0B: array.get ===")

      #L [1] Conferencia direta do opcode array.get
      mut as int64: a = was3GcArrNewFixed4(11, 22, 33, 44)
      mut as int64: obt_dir = was3GcArrGet(a, 2)
      mut as int64: esp_dir = 33
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Busca Binaria em Array GC Ordenado (search)
      mut as int64: fib = was3GcArrNewDefault(2, 8)
      mut as list of data: fvals = [5, 13, 21, 34, 55, 89, 144, 233]
      mut as int64: k = 1
      infinite { route { k > 8 ==> { break } _ ==> { mut as int64: _z = was3GcArrSet(fib, k - 1, fvals[k] as int64); k = k + 1 } } }
      mut as int64: lo = 0
      mut as int64: hi = 7
      mut as int64: pos = -1
      infinite {
            route {
                  lo > hi ==> { break }
                  _ ==> {
                        mut as int64: mid = (lo + hi) /i 2
                        mut as int64: v = was3GcArrGet(fib, mid)
                        route { v == 89 ==> { pos = mid; break } v < 89 ==> { lo = mid + 1 } _ ==> { hi = mid - 1 } }
                  }
            }
      }
      mut as int64: obt_alg = pos * 1000 + was3GcArrGet(fib, pos + 1)
      mut as int64: esp_alg = 5144
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Sorted Array Binary Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
