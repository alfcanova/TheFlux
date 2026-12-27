#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x08: array.new_fixed
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Insertion Sort em Bloco Fixo GC de 4 Elementos (sort)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB08ArrayNewFixed) {
      print("=== Opcode 0xFB 0x08: array.new_fixed ===")

      #L [1] Conferencia direta do opcode array.new_fixed
      mut as int64: a = was3GcArrNewFixed4(40, 10, 30, 20)
      mut as int64: obt_dir = was3GcArrGet(a, 0) + was3GcArrGet(a, 1) + was3GcArrGet(a, 2) + was3GcArrGet(a, 3)
      mut as int64: esp_dir = 100
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Insertion Sort em Bloco Fixo GC de 4 Elementos (sort)
      mut as int64: b = was3GcArrNewFixed4(42, 11, 29, 7)
      mut as int64: i = 1
      infinite {
            route {
                  i >= 4 ==> { break }
                  _ ==> {
                        mut as int64: key = was3GcArrGet(b, i)
                        mut as int64: j = i - 1
                        infinite {
                              route {
                                    j < 0 ==> { break }
                                    was3GcArrGet(b, j) > key ==> {
                                          mut as int64: _s = was3GcArrSet(b, j + 1, was3GcArrGet(b, j))
                                          j = j - 1
                                    }
                                    _ ==> { break }
                              }
                        }
                        mut as int64: _s2 = was3GcArrSet(b, j + 1, key)
                        i = i + 1
                  }
            }
      }
      mut as int64: obt_alg = was3GcArrGet(b, 0) * 1 + was3GcArrGet(b, 1) * 2 + was3GcArrGet(b, 2) * 3 + was3GcArrGet(b, 3) * 4
      mut as int64: esp_alg = 284
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Fixed-Block Insertion Sort) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
