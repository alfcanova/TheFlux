#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x0E: i8x16.swizzle
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: 16-Entry Dynamic PSHUFB LUT Lookup (Hash / Base64 Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD0EI8X16Swizzle) {
      print("=== Opcode 0xFD 0x0E: i8x16.swizzle ===")
      was2V128SetI8(0, 0, 65)
      was2V128SetI8(0, 1, 66)
      was2V128SetI8(0, 2, 67)
      was2V128SetI8(0, 3, 68)
      was2V128SetI8(0, 4, 90)
      was2V128SetI8(0, 5, 90)
      was2V128SetI8(0, 6, 90)
      was2V128SetI8(0, 7, 90)
      was2V128SetI8(0, 8, 90)
      was2V128SetI8(0, 9, 90)
      was2V128SetI8(0, 10, 90)
      was2V128SetI8(0, 11, 90)
      was2V128SetI8(0, 12, 90)
      was2V128SetI8(0, 13, 90)
      was2V128SetI8(0, 14, 90)
      was2V128SetI8(0, 15, 90)
      was2V128SetI8(1, 0, 2)
      was2V128SetI8(1, 1, 0)
      was2V128SetI8(1, 2, 19)
      was2V128SetI8(1, 3, 3)
      was2V128SetI8(1, 4, 16)
      was2V128SetI8(1, 5, 16)
      was2V128SetI8(1, 6, 16)
      was2V128SetI8(1, 7, 16)
      was2V128SetI8(1, 8, 16)
      was2V128SetI8(1, 9, 16)
      was2V128SetI8(1, 10, 16)
      was2V128SetI8(1, 11, 16)
      was2V128SetI8(1, 12, 16)
      was2V128SetI8(1, 13, 16)
      was2V128SetI8(1, 14, 16)
      was2V128SetI8(1, 15, 16)
      was2SimdI8x16Swizzle(2, 0, 1)
      mut as int64: esp_dir = 0
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneU(2, 2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI8x16ExtractLaneU(2, 0) + was2SimdI8x16ExtractLaneU(2, 1) + was2SimdI8x16ExtractLaneU(2, 2) + was2SimdI8x16ExtractLaneU(2, 3)
      mut as int64: esp_alg = 200
      print("Algoritmo (16-Entry Dynamic PSHUFB LUT Lookup (Hash / Base64 Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
