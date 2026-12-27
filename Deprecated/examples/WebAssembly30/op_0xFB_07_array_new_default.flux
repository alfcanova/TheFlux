#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x07: array.new_default
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Tabela Hash Aberta com Buckets Nulos Padrao (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB07ArrayNewDefault) {
      print("=== Opcode 0xFB 0x07: array.new_default ===")

      #L [1] Conferencia direta do opcode array.new_default
      mut as int64: a = was3GcArrNewDefault(3, 8)
      mut as int64: obt_dir = was3GcArrLen(a) * 10 + was3GcArrGet(a, 0)
      mut as int64: esp_dir = 80
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Tabela Hash Aberta com Buckets Nulos Padrao (hash)
      mut as int64: tbl = was3GcArrNewDefault(3, 8)
      mut as list of data: keys = [19, 27, 35, 11]
      mut as int64: ki = 1
      infinite {
            route {
                  ki > 4 ==> { break }
                  _ ==> {
                        mut as int64: key = keys[ki] as int64
                        mut as int64: slot = key % 8
                        infinite {
                              route {
                                    was3GcArrGet(tbl, slot) == 0 ==> {
                                          mut as int64: _st = was3GcArrSet(tbl, slot, was3GcStructNewNode(ki, key))
                                          break
                                    }
                                    _ ==> { slot = (slot + 1) % 8 }
                              }
                        }
                        ki = ki + 1
                  }
            }
      }
      mut as int64: obt_alg = was3GcStructGet(was3GcArrGet(tbl, 4), 1) + was3GcStructGet(was3GcArrGet(tbl, 5), 1)
      mut as int64: esp_alg = 62
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Open-Address Hash Table) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
