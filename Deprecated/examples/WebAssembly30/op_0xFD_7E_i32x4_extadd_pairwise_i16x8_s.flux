#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x7E: i32x4.extadd_pairwise_i16x8_s
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Horizontal Tree Prefix Reduction (Histogram/Sum)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD7EI32X4ExtaddPairwiseI16X8S) {
      print("=== Opcode 0xFD 0x7E: i32x4.extadd_pairwise_i16x8_s ===")
      was2V128SetI16(0, 0, -500)
      was2V128SetI16(0, 1, 1200)
      was2V128SetI16(0, 2, 40000)
      was2V128SetI16(0, 3, 1000)
      was2V128SetI16(0, 4, -100)
      was2V128SetI16(0, 5, -200)
      was2V128SetI16(0, 6, 300)
      was2V128SetI16(0, 7, 400)
      was2SimdI32x4ExtaddPairwiseI16x8S(1, 0)
      mut as int64: esp_dir = -24536
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(1, 0) + was2SimdI32x4ExtractLane(1, 1) + was2SimdI32x4ExtractLane(1, 2) + was2SimdI32x4ExtractLane(1, 3)
      mut as int64: esp_alg = -23436
      print("Algoritmo (Horizontal Tree Prefix Reduction (Histogram/Sum)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
