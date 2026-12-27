#L ==============================================================================
#L WebAssembly 3.0 Opcode 0x14: call_ref
#L Categoria: Typed Function References W3C 3.0 | Algoritmo: Insertion Sort com Dispatch Tipado via call_ref (sort)
#L ==============================================================================

use Was3Intrinsics

program (Op0x14CallRef) {
      print("=== Opcode 0x14: call_ref ===")

      #L [1] Conferencia direta do opcode call_ref
      mut as int64: esp_dir = 38
      mut as int64: obt_dir = was3CallBinRef(0, 50, 12)
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Insertion Sort com Dispatch Tipado via call_ref (sort)
      mut as list of data: xs = [42, 7, 19, 3, 25]
      mut as int64: i = 2
      infinite {
            route {
                  i > 5 ==> { break }
                  _ ==> {
                        mut as int64: key = xs[i] as int64
                        mut as int64: j = i - 1
                        infinite {
                              route {
                                    j < 1 ==> { break }
                                    was3CallBinRef(0, xs[j] as int64, key) > 0 ==> {
                                          xs[j + 1] = xs[j]
                                          j = j - 1
                                    }
                                    _ ==> { break }
                              }
                        }
                        xs[j + 1] = key
                        i = i + 1
                  }
            }
      }
      mut as int64: obt_alg = (xs[1] as int64) * 1 + (xs[2] as int64) * 2 + (xs[3] as int64) * 3 + (xs[4] as int64) * 4 + (xs[5] as int64) * 5
      mut as int64: esp_alg = 384
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Typed Comparator Sort) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
