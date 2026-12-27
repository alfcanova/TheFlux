#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x1F: f32x4.extract_lane
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, lane] -> scalar
#L Algoritmo Complementar: 4D Ray Distance Scalar Reduction (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD1FF32X4ExtractLane) {
      print("=== Opcode 0xFD 0x1F: f32x4.extract_lane ===")
      was2V128SetF32(0, 0, 1.5)
      was2V128SetF32(0, 1, -2.5)
      was2V128SetF32(0, 2, 4.0)
      was2V128SetF32(0, 3, 0.5)
      mut as float64: esp_dir = -2.5
      mut as float64: obt_dir = was2SimdF32x4ExtractLane(0, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF32x4ExtractLane(0, 0) + was2SimdF32x4ExtractLane(0, 1) + was2SimdF32x4ExtractLane(0, 2) + was2SimdF32x4ExtractLane(0, 3)
      mut as float64: esp_alg = 3.5
      print("Algoritmo (4D Ray Distance Scalar Reduction (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
