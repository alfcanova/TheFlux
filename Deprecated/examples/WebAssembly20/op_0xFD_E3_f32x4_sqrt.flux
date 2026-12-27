#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xE3: f32x4.sqrt
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: 4D Ray Traversal & Quantized Grid Search (Path/Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDE3F32X4Sqrt) {
      print("=== Opcode 0xFD 0xE3: f32x4.sqrt ===")
      was2V128SetF32(0, 0, 9.0)
      was2V128SetF32(0, 1, 16.0)
      was2V128SetF32(0, 2, 2.25)
      was2V128SetF32(0, 3, 4.0)
      was2SimdF32x4Sqrt(1, 0)
      mut as float64: esp_dir = 3.0
      mut as float64: obt_dir = was2SimdF32x4ExtractLane(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF32x4ExtractLane(1, 0) + was2SimdF32x4ExtractLane(1, 1) + was2SimdF32x4ExtractLane(1, 2) + was2SimdF32x4ExtractLane(1, 3)
      mut as float64: esp_alg = 10.5
      print("Algoritmo (4D Ray Traversal & Quantized Grid Search (Path/Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
