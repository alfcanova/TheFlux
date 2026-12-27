#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x102: i32x4.relaxed_trunc_f32x4_u
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Bucketizacao Unsigned em Histograma de 4 Canais (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD102TruncF32U) {
      print("=== Opcode 0xFD 0x102: i32x4.relaxed_trunc_f32x4_u ===")

      #L [1] Conferencia direta do opcode i32x4.relaxed_trunc_f32x4_u
      mut as int64: _v = was3SimdLoadF32x4(0, 1.5, 3.75, 0.25, 7.5)
      mut as int64: _d = was3RelTruncF32x4U(1, 0)
      mut as int64: obt_dir = was3SimdGetI32(1, 0) + was3SimdGetI32(1, 1) + was3SimdGetI32(1, 2) + was3SimdGetI32(1, 3)
      mut as int64: esp_dir = 11
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Bucketizacao Unsigned em Histograma de 4 Canais (hash)
      mut as int64: _b = was3SimdLoadF32x4(2, 2.75, 4.25, 1.5, 6.75)
      mut as int64: _q = was3RelTruncF32x4U(3, 2)
      mut as int64: obt_alg = ((was3SimdGetI32(3, 0) * 31 + was3SimdGetI32(3, 1)) * 31 + was3SimdGetI32(3, 2)) * 31 + was3SimdGetI32(3, 3)
      mut as int64: esp_alg = 63463
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (4-Channel Quantized Bucket) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
