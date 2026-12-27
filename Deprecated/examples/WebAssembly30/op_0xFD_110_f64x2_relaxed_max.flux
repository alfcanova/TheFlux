#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x110: f64x2.relaxed_max
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Norma Chebyshev em Lote para Poda Espacial (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD110F64Max) {
      print("=== Opcode 0xFD 0x110: f64x2.relaxed_max ===")

      #L [1] Conferencia direta do opcode f64x2.relaxed_max
      mut as int64: _a = was3SimdLoadF64x2(0, 4.5, 19.25)
      mut as int64: _b = was3SimdLoadF64x2(1, 13.75, 7.5)
      mut as int64: _d = was3RelF64x2Max(2, 0, 1)
      mut as float64: obt_dir = was3SimdGetF64(2, 0) + was3SimdGetF64(2, 1)
      mut as float64: esp_dir = 33.0
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Norma Chebyshev em Lote para Poda Espacial (search)
      mut as float64: cheb = was3SimdGetF64(2, 0)
      route { was3SimdGetF64(2, 1) > cheb ==> { cheb = was3SimdGetF64(2, 1) } _ ==> {} }
      mut as float64: obt_alg = cheb
      mut as float64: esp_alg = 19.25
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Chebyshev Max Pruning) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
