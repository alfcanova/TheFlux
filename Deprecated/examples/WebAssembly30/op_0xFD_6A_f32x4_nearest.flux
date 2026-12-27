#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x6A: f32x4.nearest
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: 4D Ray Traversal & Quantized Grid Search (Path/Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD6AF32X4Nearest) {
      print("=== Opcode 0xFD 0x6A: f32x4.nearest ===")
      was2V128SetF32(0, 0, 2.3)
      was2V128SetF32(0, 1, -2.7)
      was2V128SetF32(0, 2, 3.5)
      was2V128SetF32(0, 3, 2.5)
      was2SimdF32x4Nearest(1, 0)
      mut as float64: esp_dir = -3.0
      mut as float64: obt_dir = was2SimdF32x4ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF32x4ExtractLane(1, 0) + was2SimdF32x4ExtractLane(1, 1) + was2SimdF32x4ExtractLane(1, 2) + was2SimdF32x4ExtractLane(1, 3)
      mut as float64: esp_alg = 5.0
      print("Algoritmo (4D Ray Traversal & Quantized Grid Search (Path/Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
