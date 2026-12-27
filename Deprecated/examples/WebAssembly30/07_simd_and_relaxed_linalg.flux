#L ==============================================================================
#L Exemplo 07: WebAssembly 3.0 128-bit SIMD & Relaxed SIMD (f64x2.relaxed_madd)
#L ==============================================================================

use Was3Intrinsics

program (DemoSimdAndRelaxedLinalg) {
      #L Calcula (1.5 * 4.0 + 0.5) + (2.5 * 2.0 + 1.5) = 6.5 + 6.5 = 13.0 via f64x2.relaxed_madd!
      mut as float64: res = was3SimdDot2Fma(1.5, 2.5, 4.0, 2.0, 0.5, 1.5)
      print("relaxed_simd_fma=" + res)
}
