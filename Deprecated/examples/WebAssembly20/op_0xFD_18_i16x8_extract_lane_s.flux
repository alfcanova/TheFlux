#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x18: i16x8.extract_lane_s
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, lane] -> scalar
#L Algoritmo Complementar: Signed 16-bit Gradient Score Unpack (Sort Check)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD18I16X8ExtractLaneS) {
      print("=== Opcode 0xFD 0x18: i16x8.extract_lane_s ===")
      was2V128SetI16(0, 0, -400)
      was2V128SetI16(0, 1, 1200)
      was2V128SetI16(0, 2, -50)
      was2V128SetI16(0, 3, 300)
      was2V128SetI16(0, 4, 0)
      was2V128SetI16(0, 5, 0)
      was2V128SetI16(0, 6, 0)
      was2V128SetI16(0, 7, 0)
      mut as int64: esp_dir = -400
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneS(0, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI16x8ExtractLaneS(0, 0) + was2SimdI16x8ExtractLaneS(0, 1) + was2SimdI16x8ExtractLaneS(0, 2) + was2SimdI16x8ExtractLaneS(0, 3)
      mut as int64: esp_alg = 1050
      print("Algoritmo (Signed 16-bit Gradient Score Unpack (Sort Check)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
