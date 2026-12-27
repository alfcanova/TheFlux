#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xFF: f64x2.convert_low_i32x4_u
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Low-Lane 32-to-f64 Promotion for Geodesic Metric
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDFFF64X2ConvertLowI32X4U) {
      print("=== Opcode 0xFD 0xFF: f64x2.convert_low_i32x4_u ===")
      was2V128SetI32(0, 0, -50)
      was2V128SetI32(0, 1, -294967296)
      was2V128SetI32(0, 2, 0)
      was2V128SetI32(0, 3, 0)
      was2SimdF64x2ConvertLowI32x4U(1, 0)
      mut as float64: esp_dir = 4000000000.0
      mut as float64: obt_dir = was2SimdF64x2ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF64x2ExtractLane(1, 0) + was2SimdF64x2ExtractLane(1, 1)
      mut as float64: esp_alg = 8294967246.0
      print("Algoritmo (Low-Lane 32-to-f64 Promotion for Geodesic Metric) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
