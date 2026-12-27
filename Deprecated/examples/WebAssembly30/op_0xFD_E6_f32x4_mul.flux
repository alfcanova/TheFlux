#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xE6: f32x4.mul
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: 4D Euclidean k-NN Distance Search
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDE6F32X4Mul) {
      print("=== Opcode 0xFD 0xE6: f32x4.mul ===")
      was2V128SetF32(0, 0, 1.5)
      was2V128SetF32(0, 1, -2.0)
      was2V128SetF32(0, 2, 6.0)
      was2V128SetF32(0, 3, 3.0)
      was2V128SetF32(1, 0, 2.5)
      was2V128SetF32(1, 1, -2.0)
      was2V128SetF32(1, 2, 2.0)
      was2V128SetF32(1, 3, 4.0)
      was2SimdF32x4Mul(2, 0, 1)
      mut as float64: esp_dir = 12.0
      mut as float64: obt_dir = was2SimdF32x4ExtractLane(2, 2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF32x4ExtractLane(2, 0) + was2SimdF32x4ExtractLane(2, 1) + was2SimdF32x4ExtractLane(2, 2) + was2SimdF32x4ExtractLane(2, 3)
      mut as float64: esp_alg = 31.75
      print("Algoritmo (4D Euclidean k-NN Distance Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
