#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x103: i32x4.relaxed_trunc_f64x2_s_zero
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Indexacao Lat/Lon Assinada para Busca Espacial 2D (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD103TruncF64SZero) {
      print("=== Opcode 0xFD 0x103: i32x4.relaxed_trunc_f64x2_s_zero ===")

      #L [1] Conferencia direta do opcode i32x4.relaxed_trunc_f64x2_s_zero
      mut as int64: _v = was3SimdLoadF64x2(0, -23.75, -46.5)
      mut as int64: _d = was3RelTruncF64x2SZero(1, 0)
      mut as int64: obt_dir = was3SimdGetI32(1, 0) + was3SimdGetI32(1, 1) + was3SimdGetI32(1, 2) + was3SimdGetI32(1, 3)
      mut as int64: esp_dir = -69
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Indexacao Lat/Lon Assinada para Busca Espacial 2D (search)
      mut as int64: _q = was3SimdLoadF64x2(2, 35.5, 139.75)
      mut as int64: _z = was3RelTruncF64x2SZero(3, 2)
      mut as int64: obt_alg = (was3SimdGetI32(3, 0) * 1000) + was3SimdGetI32(3, 1) + was3SimdGetI32(3, 2) + was3SimdGetI32(3, 3)
      mut as int64: esp_alg = 35139
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (2D Lat/Lon Spatial Index) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
