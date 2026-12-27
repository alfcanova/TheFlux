#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x6D: i8x16.shr_u
#L Secao W3C 2.0: 5.4.8 SIMD Shift | Assinatura: [v128, i32] -> [v128]
#L Algoritmo Complementar: Vectorized Byte Bitfield Hash Rotation (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD6DI8X16ShrU) {
      print("=== Opcode 0xFD 0x6D: i8x16.shr_u ===")
      was2V128SetI8(0, 0, -64)
      was2V128SetI8(0, 1, 12)
      was2V128SetI8(0, 2, 0)
      was2V128SetI8(0, 3, 0)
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
      was2SimdI8x16ShrU(1, 0, 2)
      mut as int64: esp_dir = 48
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneU(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdI8x16ShrU(2, 1, 1)
      mut as int64: obt_alg = was2SimdI8x16ExtractLaneU(1, 1) + was2SimdI8x16ExtractLaneU(2, 1)
      mut as int64: esp_alg = 4
      print("Algoritmo (Vectorized Byte Bitfield Hash Rotation (Hash)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
