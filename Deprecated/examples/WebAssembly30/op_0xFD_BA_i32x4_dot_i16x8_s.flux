#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xBA: i32x4.dot_i16x8_s
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: Quantized INT16 Cosine Similarity Search (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDBAI32X4DotI16X8S) {
      print("=== Opcode 0xFD 0xBA: i32x4.dot_i16x8_s ===")
      was2V128SetI16(0, 0, 120)
      was2V128SetI16(0, 1, -45)
      was2V128SetI16(0, 2, 10)
      was2V128SetI16(0, 3, 20)
      was2V128SetI16(0, 4, 5)
      was2V128SetI16(0, 5, 6)
      was2V128SetI16(0, 6, 7)
      was2V128SetI16(0, 7, 8)
      was2V128SetI16(1, 0, 10)
      was2V128SetI16(1, 1, 20)
      was2V128SetI16(1, 2, 3)
      was2V128SetI16(1, 3, -4)
      was2V128SetI16(1, 4, 2)
      was2V128SetI16(1, 5, 1)
      was2V128SetI16(1, 6, 9)
      was2V128SetI16(1, 7, -2)
      was2SimdI32x4DotI16x8S(2, 0, 1)
      mut as int64: esp_dir = 300
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(2, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(2, 0) + was2SimdI32x4ExtractLane(2, 1) + was2SimdI32x4ExtractLane(2, 2) + was2SimdI32x4ExtractLane(2, 3)
      mut as int64: esp_alg = 313
      print("Algoritmo (Quantized INT16 Cosine Similarity Search (Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
