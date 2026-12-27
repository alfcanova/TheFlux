#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x10F: f64x2.relaxed_min
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Relaxamento Dual Min-Cost em Arestas Paralelas (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD10FF64Min) {
      print("=== Opcode 0xFD 0x10F: f64x2.relaxed_min ===")

      #L [1] Conferencia direta do opcode f64x2.relaxed_min
      mut as int64: _a = was3SimdLoadF64x2(0, 14.5, 9.25)
      mut as int64: _b = was3SimdLoadF64x2(1, 11.25, 12.75)
      mut as int64: _d = was3RelF64x2Min(2, 0, 1)
      mut as float64: obt_dir = was3SimdGetF64(2, 0) + was3SimdGetF64(2, 1)
      mut as float64: esp_dir = 20.5
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Relaxamento Dual Min-Cost em Arestas Paralelas (path)
      mut as int64: _c = was3SimdLoadF64x2(3, 6.75, 10.5)
      mut as int64: _d2 = was3RelF64x2Min(4, 2, 3)
      mut as float64: obt_alg = was3SimdGetF64(4, 0) + was3SimdGetF64(4, 1)
      mut as float64: esp_alg = 16.0
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Dual Min-Cost Relax) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
