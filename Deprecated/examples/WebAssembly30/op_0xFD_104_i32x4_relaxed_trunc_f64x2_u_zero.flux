#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x104: i32x4.relaxed_trunc_f64x2_u_zero
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Ranking de Distancias Quadraticas Positivas (sort)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD104TruncF64UZero) {
      print("=== Opcode 0xFD 0x104: i32x4.relaxed_trunc_f64x2_u_zero ===")

      #L [1] Conferencia direta do opcode i32x4.relaxed_trunc_f64x2_u_zero
      mut as int64: _v = was3SimdLoadF64x2(0, 125.75, 42.25)
      mut as int64: _d = was3RelTruncF64x2UZero(1, 0)
      mut as int64: obt_dir = was3SimdGetI32(1, 0) * 1000 + was3SimdGetI32(1, 1) + was3SimdGetI32(1, 2)
      mut as int64: esp_dir = 125042
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Ranking de Distancias Quadraticas Positivas (sort)
      mut as int64: d0 = was3SimdGetI32(1, 0)
      mut as int64: d1 = was3SimdGetI32(1, 1)
      mut as int64: lo = d0
      mut as int64: hi = d1
      route { d1 < d0 ==> { lo = d1; hi = d0 } _ ==> {} }
      mut as int64: obt_alg = lo * 1000 + hi
      mut as int64: esp_alg = 42125
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Distance Pair Rank Sort) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
