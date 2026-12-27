#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x16: i8x16.extract_lane_u
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, lane] -> scalar
#L Algoritmo Complementar: Unsigned Byte Bit-Budget Unpack (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD16I8X16ExtractLaneU) {
      print("=== Opcode 0xFD 0x16: i8x16.extract_lane_u ===")
      was2V128SetI8(0, 0, 240)
      was2V128SetI8(0, 1, 200)
      was2V128SetI8(0, 2, 15)
      was2V128SetI8(0, 3, 7)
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
      mut as int64: esp_dir = 200
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneU(0, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI8x16ExtractLaneU(0, 0) + was2SimdI8x16ExtractLaneU(0, 1) + was2SimdI8x16ExtractLaneU(0, 2) + was2SimdI8x16ExtractLaneU(0, 3)
      mut as int64: esp_alg = 462
      print("Algoritmo (Unsigned Byte Bit-Budget Unpack (Hash)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
