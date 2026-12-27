#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x61: i8x16.neg
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Signed Mirror Vector Negation (Sort Key)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD61I8X16Neg) {
      print("=== Opcode 0xFD 0x61: i8x16.neg ===")
      was2V128SetI8(0, 0, -45)
      was2V128SetI8(0, 1, 19)
      was2V128SetI8(0, 2, 181)
      was2V128SetI8(0, 3, -5)
      was2V128SetI8(0, 4, 0)
      was2V128SetI8(0, 5, 0)
      was2V128SetI8(0, 6, 0)
      was2V128SetI8(0, 7, 0)
      was2V128SetI8(0, 8, 0)
      was2V128SetI8(0, 9, 0)
      was2V128SetI8(0, 10, 0)
      was2V128SetI8(0, 11, 0)
      was2V128SetI8(0, 12, 0)
      was2V128SetI8(0, 13, 0)
      was2V128SetI8(0, 14, 0)
      was2V128SetI8(0, 15, 0)
      was2SimdI8x16Neg(1, 0)
      mut as int64: esp_dir = 45
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneS(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI8x16ExtractLaneS(1, 0) + was2SimdI8x16ExtractLaneS(1, 1) + was2SimdI8x16ExtractLaneS(1, 2) + was2SimdI8x16ExtractLaneS(1, 3)
      mut as int64: esp_alg = 106
      print("Algoritmo (Signed Mirror Vector Negation (Sort Key)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
