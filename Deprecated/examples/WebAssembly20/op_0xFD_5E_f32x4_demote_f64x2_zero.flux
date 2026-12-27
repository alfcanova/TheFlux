#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x5E: f32x4.demote_f64x2_zero
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Double-to-Single BVH Quantization (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD5EF32X4DemoteF64X2Zero) {
      print("=== Opcode 0xFD 0x5E: f32x4.demote_f64x2_zero ===")
      was2V128SetF64(0, 0, 3.5)
      was2V128SetF64(0, 1, -1.25)
      was2SimdF32x4DemoteF64x2Zero(1, 0)
      mut as float64: esp_dir = -1.25
      mut as float64: obt_dir = was2SimdF32x4ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF32x4ExtractLane(1, 0) + was2SimdF32x4ExtractLane(1, 1) + was2SimdF32x4ExtractLane(1, 2)
      mut as float64: esp_alg = 2.25
      print("Algoritmo (Double-to-Single BVH Quantization (Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
