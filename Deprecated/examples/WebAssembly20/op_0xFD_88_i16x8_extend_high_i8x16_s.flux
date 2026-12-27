#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x88: i16x8.extend_high_i8x16_s
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: 8-to-16 Precision Widening (Path Weight Unpack)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD88I16X8ExtendHighI8X16S) {
      print("=== Opcode 0xFD 0x88: i16x8.extend_high_i8x16_s ===")
      was2V128SetI8(0, 0, 240)
      was2V128SetI8(0, 1, 10)
      was2V128SetI8(0, 2, 200)
      was2V128SetI8(0, 3, 20)
      was2V128SetI8(0, 4, 5)
      was2V128SetI8(0, 5, 6)
      was2V128SetI8(0, 6, 7)
      was2V128SetI8(0, 7, 8)
      was2V128SetI8(0, 8, 250)
      was2V128SetI8(0, 9, 30)
      was2V128SetI8(0, 10, 180)
      was2V128SetI8(0, 11, 40)
      was2V128SetI8(0, 12, 1)
      was2V128SetI8(0, 13, 2)
      was2V128SetI8(0, 14, 3)
      was2V128SetI8(0, 15, 4)
      was2SimdI16x8ExtendHighI8x16S(1, 0)
      mut as int64: esp_dir = -6
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneS(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI16x8ExtractLaneS(1, 0) + was2SimdI16x8ExtractLaneS(1, 1) + was2SimdI16x8ExtractLaneS(1, 2) + was2SimdI16x8ExtractLaneS(1, 3)
      mut as int64: esp_alg = -12
      print("Algoritmo (8-to-16 Precision Widening (Path Weight Unpack)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
