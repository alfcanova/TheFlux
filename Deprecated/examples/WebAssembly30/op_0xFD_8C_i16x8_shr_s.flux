#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x8C: i16x8.shr_s
#L Secao W3C 2.0: 5.4.8 SIMD Shift | Assinatura: [v128, i32] -> [v128]
#L Algoritmo Complementar: 16-bit Radix Sort Bucket Key Extraction (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD8CI16X8ShrS) {
      print("=== Opcode 0xFD 0x8C: i16x8.shr_s ===")
      was2V128SetI16(0, 0, -256)
      was2V128SetI16(0, 1, 400)
      was2V128SetI16(0, 2, 0)
      was2V128SetI16(0, 3, 0)
      was2V128SetI16(0, 4, 0)
      was2V128SetI16(0, 5, 0)
      was2V128SetI16(0, 6, 0)
      was2V128SetI16(0, 7, 0)
      was2SimdI16x8ShrS(1, 0, 3)
      mut as int64: esp_dir = -32
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneS(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdI16x8ShrS(2, 1, 1)
      mut as int64: obt_alg = was2SimdI16x8ExtractLaneS(1, 1) + was2SimdI16x8ExtractLaneS(2, 1)
      mut as int64: esp_alg = 75
      print("Algoritmo (16-bit Radix Sort Bucket Key Extraction (Sort)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
