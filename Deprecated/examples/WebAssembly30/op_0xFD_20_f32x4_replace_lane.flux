#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x20: f32x4.replace_lane
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, scalar, lane] -> [v128]
#L Algoritmo Complementar: 4D Coordinate Projection Override (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD20F32X4ReplaceLane) {
      print("=== Opcode 0xFD 0x20: f32x4.replace_lane ===")
      was2V128Zero(0)
      was2SimdF32x4ReplaceLane(1, 0, 2, 6.5)
      mut as float64: esp_dir = 6.5
      mut as float64: obt_dir = was2SimdF32x4ExtractLane(1, 2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdF32x4ReplaceLane(1, 1, 0, 10.0)
      mut as float64: obt_alg = was2SimdF32x4ExtractLane(1, 2) + was2SimdF32x4ExtractLane(1, 0)
      mut as float64: esp_alg = 16.5
      print("Algoritmo (4D Coordinate Projection Override (Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
