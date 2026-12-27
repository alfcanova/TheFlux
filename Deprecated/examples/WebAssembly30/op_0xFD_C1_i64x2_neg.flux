#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xC1: i64x2.neg
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Signed Key Symmetry Negation (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDC1I64X2Neg) {
      print("=== Opcode 0xFD 0xC1: i64x2.neg ===")
      was2V128SetI64(0, 0, -5000000000)
      was2V128SetI64(0, 1, 12000000000)
      was2SimdI64x2Neg(1, 0)
      mut as int64: esp_dir = 5000000000
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI64x2ExtractLane(1, 0) + was2SimdI64x2ExtractLane(1, 1)
      mut as int64: esp_alg = -7000000000
      print("Algoritmo (Signed Key Symmetry Negation (Sort)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
