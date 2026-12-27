#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x81: i16x8.neg
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Signed Key Symmetry Negation (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD81I16X8Neg) {
      print("=== Opcode 0xFD 0x81: i16x8.neg ===")
      was2V128SetI16(0, 0, -300)
      was2V128SetI16(0, 1, 400)
      was2V128SetI16(0, 2, -50)
      was2V128SetI16(0, 3, 25)
      was2V128SetI16(0, 4, 0)
      was2V128SetI16(0, 5, 0)
      was2V128SetI16(0, 6, 0)
      was2V128SetI16(0, 7, 0)
      was2SimdI16x8Neg(1, 0)
      mut as int64: esp_dir = 300
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneS(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI16x8ExtractLaneS(1, 0) + was2SimdI16x8ExtractLaneS(1, 1) + was2SimdI16x8ExtractLaneS(1, 2) + was2SimdI16x8ExtractLaneS(1, 3)
      mut as int64: esp_alg = -75
      print("Algoritmo (Signed Key Symmetry Negation (Sort)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
