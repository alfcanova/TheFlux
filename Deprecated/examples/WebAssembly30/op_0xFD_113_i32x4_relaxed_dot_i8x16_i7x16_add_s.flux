#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x113: i32x4.relaxed_dot_i8x16_i7x16_add_s
#L Categoria: Relaxed SIMD AI/Quantized W3C 3.0 | Algoritmo: Camada Densa GEMV Quantizada Acumulada (hash/embedding)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD113DotI32AddS) {
      print("=== Opcode 0xFD 0x113: i32x4.relaxed_dot_i8x16_i7x16_add_s ===")

      #L [1] Conferencia direta do opcode i32x4.relaxed_dot_i8x16_i7x16_add_s
      mut as int64: _s0a = was3SimdLoadI8x16Lo(0, 10, -5, 20, 3, -12, 8, 15, -4)
      mut as int64: _s0b = was3SimdLoadI8x16Hi(0, 30, 2, -7, 9, 11, -6, 25, 1)
      mut as int64: _s1a = was3SimdLoadI8x16Lo(1, 4, 7, 3, 9, 5, 11, 2, 8)
      mut as int64: _s1b = was3SimdLoadI8x16Hi(1, 6, 10, 4, 12, 7, 3, 5, 15)
      mut as int64: _c = was3SimdLoadI32x4(2, 100, -50, 200, 25)
      mut as int64: _d = was3RelI32x4DotAddS(3, 0, 1, 2)
      mut as int64: obt_dir = was3SimdGetI32(3, 0) + was3SimdGetI32(3, 1)
      mut as int64: esp_dir = 168
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Camada Densa GEMV Quantizada Acumulada (hash/embedding)
      mut as int64: sum = 0
      mut as int64: k = 0
      infinite { route { k >= 4 ==> { break } _ ==> { sum = sum + was3SimdGetI32(3, k); k = k + 1 } } }
      mut as int64: obt_alg = sum
      mut as int64: esp_alg = 872
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Quantized GEMV Layer) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
