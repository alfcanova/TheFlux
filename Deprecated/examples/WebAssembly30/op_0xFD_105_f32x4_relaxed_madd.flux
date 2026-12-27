#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x105: f32x4.relaxed_madd
#L Categoria: Relaxed SIMD FMA W3C 3.0 | Algoritmo: Busca Vetorial k-NN 4D via f32x4.relaxed_madd (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD105F32Madd) {
      print("=== Opcode 0xFD 0x105: f32x4.relaxed_madd ===")

      #L [1] Conferencia direta do opcode f32x4.relaxed_madd
      mut as int64: _a = was3SimdLoadF32x4(0, 1.5, 2.0, -1.5, 0.5)
      mut as int64: _b = was3SimdLoadF32x4(1, 2.0, 1.5, 2.0, 4.0)
      mut as int64: _c = was3SimdLoadF32x4(2, 0.5, 1.0, 4.25, -0.5)
      mut as int64: _d = was3RelF32x4Madd(3, 0, 1, 2)
      mut as float64: obt_dir = was3SimdGetF32(3, 0) + was3SimdGetF32(3, 2)
      mut as float64: esp_dir = 4.75
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Busca Vetorial k-NN 4D via f32x4.relaxed_madd (search)
      mut as int64: _z = was3SimdLoadF32x4(4, 0.0, 0.0, 0.0, 0.0)
      mut as int64: _q1 = was3SimdLoadF32x4(5, 1.0, 2.0, 3.0, 1.0)
      mut as int64: _p1 = was3SimdLoadF32x4(6, 2.0, 1.5, 0.5, 1.5)
      mut as int64: _r1 = was3RelF32x4Madd(7, 5, 6, 4)
      mut as float64: score1 = was3SimdGetF32(7, 0) + was3SimdGetF32(7, 1) + was3SimdGetF32(7, 2) + was3SimdGetF32(7, 3)
      mut as float64: obt_alg = score1
      mut as float64: esp_alg = 8.0
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (4D k-NN Vector Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
