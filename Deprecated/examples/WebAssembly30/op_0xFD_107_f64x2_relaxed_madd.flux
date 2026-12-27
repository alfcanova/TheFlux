#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x107: f64x2.relaxed_madd
#L Categoria: Relaxed SIMD FMA W3C 3.0 | Algoritmo: Avaliacao Polinomial de Horner Dual 64-bit (hash/linalg)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD107F64Madd) {
      print("=== Opcode 0xFD 0x107: f64x2.relaxed_madd ===")

      #L [1] Conferencia direta do opcode f64x2.relaxed_madd
      mut as int64: _a = was3SimdLoadF64x2(0, 2.5, 4.0)
      mut as int64: _b = was3SimdLoadF64x2(1, 1.5, 2.5)
      mut as int64: _c = was3SimdLoadF64x2(2, 0.25, -1.5)
      mut as int64: _d = was3RelF64x2Madd(3, 0, 1, 2)
      mut as float64: obt_dir = was3SimdGetF64(3, 0) + was3SimdGetF64(3, 1)
      mut as float64: esp_dir = 12.5
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Avaliacao Polinomial de Horner Dual 64-bit (hash/linalg)
      mut as int64: _c2 = was3SimdLoadF64x2(4, 1.5, 2.0)
      mut as int64: _d2 = was3RelF64x2Madd(5, 3, 1, 4)
      mut as float64: obt_alg = was3SimdGetF64(5, 0) + was3SimdGetF64(5, 1)
      mut as float64: esp_alg = 30.75
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Dual Horner Poly Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
