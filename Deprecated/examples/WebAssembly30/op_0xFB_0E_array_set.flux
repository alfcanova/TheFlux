#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x0E: array.set
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Selection Sort In-Place via array.set GC (sort)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB0EArraySet) {
      print("=== Opcode 0xFB 0x0E: array.set ===")

      #L [1] Conferencia direta do opcode array.set
      mut as int64: a = was3GcArrNewDefault(2, 4)
      mut as int64: _w = was3GcArrSet(a, 2, 777)
      mut as int64: obt_dir = was3GcArrGet(a, 2)
      mut as int64: esp_dir = 777
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Selection Sort In-Place via array.set GC (sort)
      mut as int64: xs = was3GcArrNewDefault(2, 5)
      mut as list of data: init = [64, 25, 12, 22, 11]
      mut as int64: k = 1
      infinite { route { k > 5 ==> { break } _ ==> { mut as int64: _p = was3GcArrSet(xs, k - 1, init[k] as int64); k = k + 1 } } }
      mut as int64: i = 0
      infinite {
            route {
                  i >= 4 ==> { break }
                  _ ==> {
                        mut as int64: min_i = i
                        mut as int64: j = i + 1
                        infinite {
                              route {
                                    j >= 5 ==> { break }
                                    was3GcArrGet(xs, j) < was3GcArrGet(xs, min_i) ==> { min_i = j }
                                    _ ==> {}
                              }
                              j = j + 1
                        }
                        mut as int64: tmp = was3GcArrGet(xs, i)
                        mut as int64: _s1 = was3GcArrSet(xs, i, was3GcArrGet(xs, min_i))
                        mut as int64: _s2 = was3GcArrSet(xs, min_i, tmp)
                        i = i + 1
                  }
            }
      }
      mut as int64: obt_alg = was3GcArrGet(xs, 0) * 1 + was3GcArrGet(xs, 1) * 2 + was3GcArrGet(xs, 2) * 3 + was3GcArrGet(xs, 3) * 4 + was3GcArrGet(xs, 4) * 5
      mut as int64: esp_alg = 521
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (In-Place Selection Sort) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
