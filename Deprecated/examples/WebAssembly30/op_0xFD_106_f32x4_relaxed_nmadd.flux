#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x106: f32x4.relaxed_nmadd
#L Categoria: Relaxed SIMD FMA W3C 3.0 | Algoritmo: Calculo de Residuo Euclidiano para K-Means (sort/cluster)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD106F32Nmadd) {
      print("=== Opcode 0xFD 0x106: f32x4.relaxed_nmadd ===")

      #L [1] Conferencia direta do opcode f32x4.relaxed_nmadd
      mut as int64: _a = was3SimdLoadF32x4(0, 1.5, 2.0, 3.0, 0.5)
      mut as int64: _b = was3SimdLoadF32x4(1, 2.0, 1.5, 2.0, 2.0)
      mut as int64: _c = was3SimdLoadF32x4(2, 10.5, 5.0, 8.25, 3.5)
      mut as int64: _d = was3RelF32x4Nmadd(3, 0, 1, 2)
      mut as float64: obt_dir = was3SimdGetF32(3, 0) + was3SimdGetF32(3, 2)
      mut as float64: esp_dir = 9.75
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Calculo de Residuo Euclidiano para K-Means (sort/cluster)
      mut as float64: obt_alg = was3SimdGetF32(3, 0) + was3SimdGetF32(3, 1) + was3SimdGetF32(3, 2) + was3SimdGetF32(3, 3)
      mut as float64: esp_alg = 14.25
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (K-Means Residual Sort) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
