#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x09: array.new_data
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Busca Binaria em Dicionario Passivo Empacotado (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB09ArrayNewData) {
      print("=== Opcode 0xFB 0x09: array.new_data ===")

      #L [1] Conferencia direta do opcode array.new_data
      mut as int64: a = was3GcArrNewData(0, 0, 8)
      mut as int64: obt_dir = was3GcArrGetU(a, 0) + was3GcArrGetU(a, 7)
      mut as int64: esp_dir = 90
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Busca Binaria em Dicionario Passivo Empacotado (search)
      mut as int64: dict = was3GcArrNewData(0, 0, 8)
      mut as int64: lo = 0
      mut as int64: hi = 7
      mut as int64: found = -1
      infinite {
            route {
                  lo > hi ==> { break }
                  _ ==> {
                        mut as int64: mid = (lo + hi) /i 2
                        mut as int64: v = was3GcArrGetU(dict, mid)
                        route {
                              v == 60 ==> { found = mid; break }
                              v < 60 ==> { lo = mid + 1 }
                              _ ==> { hi = mid - 1 }
                        }
                  }
            }
      }
      mut as int64: obt_alg = found * 10 + was3GcArrGetU(dict, 2)
      mut as int64: esp_alg = 80
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Packed Data Binary Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
