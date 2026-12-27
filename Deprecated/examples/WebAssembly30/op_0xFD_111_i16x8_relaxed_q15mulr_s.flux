#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x111: i16x8.relaxed_q15mulr_s
#L Categoria: Relaxed SIMD Fixed-Point W3C 3.0 | Algoritmo: Correlacao Cruzada Q15 para Casamento de Sinais (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD111Q15Mulr) {
      print("=== Opcode 0xFD 0x111: i16x8.relaxed_q15mulr_s ===")

      #L [1] Conferencia direta do opcode i16x8.relaxed_q15mulr_s
      mut as int64: _a = was3SimdLoadI16x8(0, 16384, -10000, 8192, 24576, 4096, -16384, 12000, 6000)
      mut as int64: _b = was3SimdLoadI16x8(1, 16384, 10000, 16384, 8192, 16384, -8192, 4096, 8192)
      mut as int64: _d = was3RelI16x8Q15MulrS(2, 0, 1)
      mut as int64: obt_dir = was3SimdGetI16S(2, 0) * 10000 + was3SimdGetI16S(2, 1)
      mut as int64: esp_dir = 81916948
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Correlacao Cruzada Q15 para Casamento de Sinais (search)
      mut as int64: corr = 0
      mut as int64: k = 0
      infinite { route { k >= 8 ==> { break } _ ==> { corr = corr + was3SimdGetI16S(2, k); k = k + 1 } } }
      mut as int64: obt_alg = corr
      mut as int64: esp_alg = 24524
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Q15 Signal Correlation) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
