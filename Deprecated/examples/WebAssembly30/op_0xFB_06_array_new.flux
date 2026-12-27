#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x06: array.new
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Inicializacao de Crivo Booleano DP GC (path/DP)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB06ArrayNew) {
      print("=== Opcode 0xFB 0x06: array.new ===")

      #L [1] Conferencia direta do opcode array.new
      mut as int64: a = was3GcArrNew(2, 77, 6)
      mut as int64: obt_dir = was3GcArrGet(a, 0) + was3GcArrGet(a, 5)
      mut as int64: esp_dir = 154
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Inicializacao de Crivo Booleano DP GC (path/DP)
      mut as int64: sv = was3GcArrNew(2, 1, 12)
      mut as int64: _z0 = was3GcArrSet(sv, 0, 0)
      mut as int64: _z1 = was3GcArrSet(sv, 1, 0)
      mut as int64: p = 2
      infinite {
            route {
                  p >= 12 ==> { break }
                  was3GcArrGet(sv, p) == 1 ==> {
                        mut as int64: m = p + p
                        infinite {
                              route {
                                    m >= 12 ==> { break }
                                    _ ==> { mut as int64: _zm = was3GcArrSet(sv, m, 0); m = m + p }
                              }
                        }
                  }
                  _ ==> {}
            }
            p = p + 1
      }
      mut as int64: obt_alg = 0
      mut as int64: k = 0
      infinite {
            route {
                  k >= 12 ==> { break }
                  was3GcArrGet(sv, k) == 1 ==> { obt_alg = obt_alg + k }
                  _ ==> {}
            }
            k = k + 1
      }
      mut as int64: esp_alg = 28
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (DP Sieve Table) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
