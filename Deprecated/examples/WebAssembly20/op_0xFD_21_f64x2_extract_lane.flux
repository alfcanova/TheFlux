#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x21: f64x2.extract_lane
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, lane] -> scalar
#L Algoritmo Complementar: 2D Geodesic Metric Unpack (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD21F64X2ExtractLane) {
      print("=== Opcode 0xFD 0x21: f64x2.extract_lane ===")
      was2V128SetF64(0, 0, 12.5)
      was2V128SetF64(0, 1, -3.25)
      mut as float64: esp_dir = -3.25
      mut as float64: obt_dir = was2SimdF64x2ExtractLane(0, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF64x2ExtractLane(0, 0) + was2SimdF64x2ExtractLane(0, 1)
      mut as float64: esp_alg = 9.25
      print("Algoritmo (2D Geodesic Metric Unpack (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
