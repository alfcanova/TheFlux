#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x101: i32x4.relaxed_trunc_f32x4_s
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Quantizacao Espacial Assinada para Grade A* (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD101TruncF32S) {
      print("=== Opcode 0xFD 0x101: i32x4.relaxed_trunc_f32x4_s ===")

      #L [1] Conferencia direta do opcode i32x4.relaxed_trunc_f32x4_s
      mut as int64: _v = was3SimdLoadF32x4(0, -3.75, 4.5, -12.25, 9.5)
      mut as int64: _d = was3RelTruncF32x4S(1, 0)
      mut as int64: obt_dir = was3SimdGetI32(1, 0) * 100 + was3SimdGetI32(1, 1)
      mut as int64: esp_dir = -296
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Quantizacao Espacial Assinada para Grade A* (path)
      mut as int64: _q = was3RelTruncF32x4S(2, 0)
      mut as int64: dx = was3SimdGetI32(2, 0) - was3SimdGetI32(2, 2)
      route { dx < 0 ==> { dx = 0 - dx } _ ==> {} }
      mut as int64: dy = was3SimdGetI32(2, 1) - was3SimdGetI32(2, 3)
      route { dy < 0 ==> { dy = 0 - dy } _ ==> {} }
      mut as int64: obt_alg = dx + dy
      mut as int64: esp_alg = 14
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (A* Signed Quantization) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
