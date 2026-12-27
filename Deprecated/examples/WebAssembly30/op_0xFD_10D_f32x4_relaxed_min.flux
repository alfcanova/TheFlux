#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x10D: f32x4.relaxed_min
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Estagio Min de Rede de Ordenacao 4-Elementos f32 (sort)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD10DF32Min) {
      print("=== Opcode 0xFD 0x10D: f32x4.relaxed_min ===")

      #L [1] Conferencia direta do opcode f32x4.relaxed_min
      mut as int64: _a = was3SimdLoadF32x4(0, 5.5, 1.25, -3.5, 8.0)
      mut as int64: _b = was3SimdLoadF32x4(1, 2.5, 4.75, -1.5, 6.25)
      mut as int64: _d = was3RelF32x4Min(2, 0, 1)
      mut as float64: obt_dir = was3SimdGetF32(2, 0) + was3SimdGetF32(2, 1) + was3SimdGetF32(2, 2) + was3SimdGetF32(2, 3)
      mut as float64: esp_dir = 6.5
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Estagio Min de Rede de Ordenacao 4-Elementos f32 (sort)
      mut as int64: _p1 = was3SimdLoadF32x4(3, 9.0, 2.5, 7.5, 1.25)
      mut as int64: _p2 = was3SimdLoadF32x4(4, 2.5, 9.0, 1.25, 7.5)
      mut as int64: _n = was3RelF32x4Min(5, 3, 4)
      mut as float64: g_min = was3SimdGetF32(5, 0)
      route { was3SimdGetF32(5, 2) < g_min ==> { g_min = was3SimdGetF32(5, 2) } _ ==> {} }
      mut as float64: obt_alg = g_min
      mut as float64: esp_alg = 1.25
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Sorting Network Min) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
