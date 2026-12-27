#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x5F: f64x2.promote_low_f32x4
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: High-Precision Geodesic Refinement (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD5FF64X2PromoteLowF32X4) {
      print("=== Opcode 0xFD 0x5F: f64x2.promote_low_f32x4 ===")
      was2V128SetF32(0, 0, 1.5)
      was2V128SetF32(0, 1, -4.25)
      was2V128SetF32(0, 2, 9.0)
      was2V128SetF32(0, 3, 2.0)
      was2SimdF64x2PromoteLowF32x4(1, 0)
      mut as float64: esp_dir = -4.25
      mut as float64: obt_dir = was2SimdF64x2ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF64x2ExtractLane(1, 0) + was2SimdF64x2ExtractLane(1, 1)
      mut as float64: esp_alg = -2.75
      print("Algoritmo (High-Precision Geodesic Refinement (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
