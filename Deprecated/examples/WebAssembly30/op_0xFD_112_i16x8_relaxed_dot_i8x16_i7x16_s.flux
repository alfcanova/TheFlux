#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x112: i16x8.relaxed_dot_i8x16_i7x16_s
#L Categoria: Relaxed SIMD AI/Quantized W3C 3.0 | Algoritmo: Convolucao Quantizada INT8xINT7 de 8 Canais (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD112DotI16S) {
      print("=== Opcode 0xFD 0x112: i16x8.relaxed_dot_i8x16_i7x16_s ===")

      #L [1] Conferencia direta do opcode i16x8.relaxed_dot_i8x16_i7x16_s
      mut as int64: _s0a = was3SimdLoadI8x16Lo(0, 10, -5, 20, 3, -12, 8, 15, -4)
      mut as int64: _s0b = was3SimdLoadI8x16Hi(0, 30, 2, -7, 9, 11, -6, 25, 1)
      mut as int64: _s1a = was3SimdLoadI8x16Lo(1, 4, 7, 3, 9, 5, 11, 2, 8)
      mut as int64: _s1b = was3SimdLoadI8x16Hi(1, 6, 10, 4, 12, 7, 3, 5, 15)
      mut as int64: _d = was3RelI16x8DotS(2, 0, 1)
      mut as int64: obt_dir = was3SimdGetI16S(2, 0) * 100 + was3SimdGetI16S(2, 1)
      mut as int64: esp_dir = 587
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Convolucao Quantizada INT8xINT7 de 8 Canais (search)
      mut as int64: best_ch = 0
      mut as int64: best_v = was3SimdGetI16S(2, 0)
      mut as int64: k = 1
      infinite {
            route {
                  k >= 8 ==> { break }
                  _ ==> {
                        mut as int64: cv = was3SimdGetI16S(2, k)
                        route { cv > best_v ==> { best_v = cv; best_ch = k } _ ==> {} }
                        k = k + 1
                  }
            }
      }
      mut as int64: obt_alg = best_ch * 1000 + best_v
      mut as int64: esp_alg = 4200
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (INT8xINT7 FIR Filter) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
