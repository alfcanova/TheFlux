#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x1C: ref.i31
#L Categoria: Wasm GC Unboxed Ints W3C 3.0 | Algoritmo: Ordenacao Sem Alocacao de Heap via ref.i31 Empacotado (sort)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB1CRefI31) {
      print("=== Opcode 0xFB 0x1C: ref.i31 ===")

      #L [1] Conferencia direta do opcode ref.i31
      mut as int64: r = was3GcRefI31(987654)
      mut as int64: obt_dir = was3GcI31GetS(r)
      mut as int64: esp_dir = 987654
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Ordenacao Sem Alocacao de Heap via ref.i31 Empacotado (sort)
      mut as int64: rarr = was3GcArrNewDefault(3, 5)
      mut as list of data: raw = [35, 12, 48, 7, 21]
      mut as int64: k = 1
      infinite { route { k > 5 ==> { break } _ ==> { mut as int64: _w = was3GcArrSet(rarr, k - 1, was3GcRefI31(raw[k] as int64)); k = k + 1 } } }
      mut as int64: i = 0
      infinite {
            route {
                  i >= 4 ==> { break }
                  _ ==> {
                        mut as int64: j = i + 1
                        infinite {
                              route {
                                    j >= 5 ==> { break }
                                    was3GcI31GetS(was3GcArrGet(rarr, j)) < was3GcI31GetS(was3GcArrGet(rarr, i)) ==> {
                                          mut as int64: t = was3GcArrGet(rarr, i)
                                          mut as int64: _s1 = was3GcArrSet(rarr, i, was3GcArrGet(rarr, j))
                                          mut as int64: _s2 = was3GcArrSet(rarr, j, t)
                                    }
                                    _ ==> {}
                              }
                              j = j + 1
                        }
                        i = i + 1
                  }
            }
      }
      mut as int64: obt_alg = was3GcI31GetS(was3GcArrGet(rarr, 0)) + was3GcI31GetS(was3GcArrGet(rarr, 4)) * 10
      mut as int64: esp_alg = 487
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Zero-Alloc i31 Sort) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
