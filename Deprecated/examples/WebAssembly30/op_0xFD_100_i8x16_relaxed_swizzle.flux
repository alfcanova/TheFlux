#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x100: i8x16.relaxed_swizzle
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Permutacao Rapida de LUT 16-Entradas em Bloco (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD100RelaxedSwizzle) {
      print("=== Opcode 0xFD 0x100: i8x16.relaxed_swizzle ===")

      #L [1] Conferencia direta do opcode i8x16.relaxed_swizzle
      mut as int64: _s0a = was3SimdLoadI8x16Lo(0, 10, 20, 30, 40, 50, 60, 70, 80)
      mut as int64: _s0b = was3SimdLoadI8x16Hi(0, 90, 100, 110, 120, 11, 22, 33, 44)
      mut as int64: _s1a = was3SimdLoadI8x16Lo(1, 15, 3, 7, 0, 12, 5, 9, 1)
      mut as int64: _s1b = was3SimdLoadI8x16Hi(1, 14, 2, 11, 6, 4, 13, 8, 10)
      mut as int64: _d = was3RelI8x16Swizzle(2, 0, 1)
      mut as int64: obt_dir = was3SimdGetI8U(2, 0) * 100 + was3SimdGetI8U(2, 1)
      mut as int64: esp_dir = 4440
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Permutacao Rapida de LUT 16-Entradas em Bloco (hash)
      mut as int64: _dst = was3RelI8x16Swizzle(3, 2, 1)
      mut as int64: obt_alg = was3SimdGetI8U(2, 0) * 1 + was3SimdGetI8U(2, 1) * 2 + was3SimdGetI8U(2, 2) * 3 + was3SimdGetI8U(2, 3) * 4
      mut as int64: esp_alg = 404
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (LUT Byte Swizzle) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
