#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xAA: i32x4.extend_high_i16x8_u
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: 16-to-32 Widening Sum for Overflow-Free Aggregation
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDAAI32X4ExtendHighI16X8U) {
      print("=== Opcode 0xFD 0xAA: i32x4.extend_high_i16x8_u ===")
      was2V128SetI16(0, 0, 65500)
      was2V128SetI16(0, 1, 100)
      was2V128SetI16(0, 2, 50000)
      was2V128SetI16(0, 3, 200)
      was2V128SetI16(0, 4, 65400)
      was2V128SetI16(0, 5, 300)
      was2V128SetI16(0, 6, 40000)
      was2V128SetI16(0, 7, 500)
      was2SimdI32x4ExtendHighI16x8U(1, 0)
      mut as int64: esp_dir = 65400
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(1, 0) + was2SimdI32x4ExtractLane(1, 1) + was2SimdI32x4ExtractLane(1, 2) + was2SimdI32x4ExtractLane(1, 3)
      mut as int64: esp_alg = 106200
      print("Algoritmo (16-to-32 Widening Sum for Overflow-Free Aggregation) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
