#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x62: i8x16.popcnt
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Hamming LSH Signature Popcnt (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD62I8X16Popcnt) {
      print("=== Opcode 0xFD 0x62: i8x16.popcnt ===")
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
      was2SimdI8x16Popcnt(1, 0)
      mut as int64: esp_dir = 5
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneU(1, 2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI8x16ExtractLaneU(1, 0) + was2SimdI8x16ExtractLaneU(1, 1) + was2SimdI8x16ExtractLaneU(1, 2) + was2SimdI8x16ExtractLaneU(1, 3)
      mut as int64: esp_alg = 20
      print("Algoritmo (Hamming LSH Signature Popcnt (Hash)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
