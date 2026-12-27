#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x108: f64x2.relaxed_nmadd
#L Categoria: Relaxed SIMD FMA W3C 3.0 | Algoritmo: Passo Ortogonal Gram-Schmidt 2D em Trajetoria (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD108F64Nmadd) {
      print("=== Opcode 0xFD 0x108: f64x2.relaxed_nmadd ===")

      #L [1] Conferencia direta do opcode f64x2.relaxed_nmadd
      mut as int64: _u = was3SimdLoadF64x2(0, 2.0, 4.0)
      mut as int64: _p = was3SimdLoadF64x2(1, 1.5, 1.5)
      mut as int64: _v = was3SimdLoadF64x2(2, 5.5, 7.25)
      mut as int64: _d = was3RelF64x2Nmadd(3, 0, 1, 2)
      mut as float64: obt_dir = was3SimdGetF64(3, 0) + was3SimdGetF64(3, 1)
      mut as float64: esp_dir = 3.75
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Passo Ortogonal Gram-Schmidt 2D em Trajetoria (path)
      mut as int64: _d2 = was3RelF64x2Nmadd(4, 3, 1, 2)
      mut as float64: obt_alg = was3SimdGetF64(4, 0) + was3SimdGetF64(4, 1)
      mut as float64: esp_alg = 7.125
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Gram-Schmidt 2D Step) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
