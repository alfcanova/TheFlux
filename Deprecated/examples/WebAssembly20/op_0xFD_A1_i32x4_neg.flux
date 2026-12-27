#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xA1: i32x4.neg
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Signed Key Symmetry Negation (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDA1I32X4Neg) {
      print("=== Opcode 0xFD 0xA1: i32x4.neg ===")
      was2V128SetI32(0, 0, -1000)
      was2V128SetI32(0, 1, 200)
      was2V128SetI32(0, 2, -300)
      was2V128SetI32(0, 3, 400)
      was2SimdI32x4Neg(1, 0)
      mut as int64: esp_dir = 1000
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(1, 0) + was2SimdI32x4ExtractLane(1, 1) + was2SimdI32x4ExtractLane(1, 2) + was2SimdI32x4ExtractLane(1, 3)
      mut as int64: esp_alg = 700
      print("Algoritmo (Signed Key Symmetry Negation (Sort)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
