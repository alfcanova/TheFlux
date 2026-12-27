#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x7D: i16x8.extadd_pairwise_i8x16_u
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Tree Reduction Pairwise Sum (Hash/Histogram)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD7DI16X8ExtaddPairwiseI8X16U) {
      print("=== Opcode 0xFD 0x7D: i16x8.extadd_pairwise_i8x16_u ===")
      was2V128SetI8(0, 0, -10)
      was2V128SetI8(0, 1, 20)
      was2V128SetI8(0, 2, 200)
      was2V128SetI8(0, 3, 10)
      was2V128SetI8(0, 4, -30)
      was2V128SetI8(0, 5, -40)
      was2V128SetI8(0, 6, 150)
      was2V128SetI8(0, 7, 120)
      was2V128SetI8(0, 8, 0)
      was2V128SetI8(0, 9, 0)
      was2V128SetI8(0, 10, 0)
      was2V128SetI8(0, 11, 0)
      was2V128SetI8(0, 12, 0)
      was2V128SetI8(0, 13, 0)
      was2V128SetI8(0, 14, 0)
      was2V128SetI8(0, 15, 0)
      was2SimdI16x8ExtaddPairwiseI8x16U(1, 0)
      mut as int64: esp_dir = 210
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneU(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI16x8ExtractLaneU(1, 0) + was2SimdI16x8ExtractLaneU(1, 1) + was2SimdI16x8ExtractLaneU(1, 2) + was2SimdI16x8ExtractLaneU(1, 3)
      mut as int64: esp_alg = 1188
      print("Algoritmo (Tree Reduction Pairwise Sum (Hash/Histogram)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
