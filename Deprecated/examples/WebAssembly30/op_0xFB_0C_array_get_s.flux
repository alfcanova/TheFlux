#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x0C: array.get_s
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Kadane Soma Maxima em Array Byte GC Assinado (search/window)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB0CArrayGetS) {
      print("=== Opcode 0xFB 0x0C: array.get_s ===")

      #L [1] Conferencia direta do opcode array.get_s
      mut as int64: a = was3GcArrNewData(0, 8, 4)
      mut as int64: obt_dir = was3GcArrGetS(a, 2) + was3GcArrGetS(a, 3)
      mut as int64: esp_dir = -1
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Kadane Soma Maxima em Array Byte GC Assinado (search/window)
      mut as int64: sig = was3GcArrNewDefault(0, 8)
      mut as list of data: samples = [4, -9, 6, 5, -2, 7, -10, 3]
      mut as int64: k = 1
      infinite { route { k > 8 ==> { break } _ ==> { mut as int64: _w = was3GcArrSet(sig, k - 1, samples[k] as int64); k = k + 1 } } }
      mut as int64: cur = 0
      mut as int64: best = -9999
      k = 0
      infinite {
            route {
                  k >= 8 ==> { break }
                  _ ==> {
                        mut as int64: x = was3GcArrGetS(sig, k)
                        cur = cur + x
                        route { x > cur ==> { cur = x } _ ==> {} }
                        route { cur > best ==> { best = cur } _ ==> {} }
                        k = k + 1
                  }
            }
      }
      mut as int64: obt_alg = best
      mut as int64: esp_alg = 16
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Kadane Signed Array) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
