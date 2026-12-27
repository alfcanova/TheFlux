#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x9F: i16x8.extmul_high_i8x16_u
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: Overflow-Free Byte Polynomial Hash Convolution (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD9FI16X8ExtmulHighI8X16U) {
      print("=== Opcode 0xFD 0x9F: i16x8.extmul_high_i8x16_u ===")
      was2V128SetI8(0, 0, 12)
      was2V128SetI8(0, 1, 200)
      was2V128SetI8(0, 2, -5)
      was2V128SetI8(0, 3, 10)
      was2V128SetI8(0, 4, 1)
      was2V128SetI8(0, 5, 1)
      was2V128SetI8(0, 6, 1)
      was2V128SetI8(0, 7, 1)
      was2V128SetI8(0, 8, 30)
      was2V128SetI8(0, 9, 150)
      was2V128SetI8(0, 10, -8)
      was2V128SetI8(0, 11, 12)
      was2V128SetI8(0, 12, 2)
      was2V128SetI8(0, 13, 2)
      was2V128SetI8(0, 14, 2)
      was2V128SetI8(0, 15, 2)
      was2V128SetI8(1, 0, -4)
      was2V128SetI8(1, 1, 2)
      was2V128SetI8(1, 2, 10)
      was2V128SetI8(1, 3, 3)
      was2V128SetI8(1, 4, 1)
      was2V128SetI8(1, 5, 1)
      was2V128SetI8(1, 6, 1)
      was2V128SetI8(1, 7, 1)
      was2V128SetI8(1, 8, 5)
      was2V128SetI8(1, 9, 3)
      was2V128SetI8(1, 10, -6)
      was2V128SetI8(1, 11, 4)
      was2V128SetI8(1, 12, 2)
      was2V128SetI8(1, 13, 2)
      was2V128SetI8(1, 14, 2)
      was2V128SetI8(1, 15, 2)
      was2SimdI16x8ExtmulHighI8x16U(2, 0, 1)
      mut as int64: esp_dir = 450
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneU(2, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI16x8ExtractLaneU(2, 0) + was2SimdI16x8ExtractLaneU(2, 1) + was2SimdI16x8ExtractLaneU(2, 2) + was2SimdI16x8ExtractLaneU(2, 3)
      mut as int64: esp_alg = 62648
      print("Algoritmo (Overflow-Free Byte Polynomial Hash Convolution (Hash)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
