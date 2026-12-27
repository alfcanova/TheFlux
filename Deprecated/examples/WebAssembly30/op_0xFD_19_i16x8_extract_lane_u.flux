#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x19: i16x8.extract_lane_u
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, lane] -> scalar
#L Algoritmo Complementar: Unsigned 16-bit Histogram Total
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD19I16X8ExtractLaneU) {
      print("=== Opcode 0xFD 0x19: i16x8.extract_lane_u ===")
      was2V128SetI16(0, 0, 50000)
      was2V128SetI16(0, 1, 1000)
      was2V128SetI16(0, 2, 300)
      was2V128SetI16(0, 3, 200)
      was2V128SetI16(0, 4, 0)
      was2V128SetI16(0, 5, 0)
      was2V128SetI16(0, 6, 0)
      was2V128SetI16(0, 7, 0)
      mut as int64: esp_dir = 50000
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneU(0, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI16x8ExtractLaneU(0, 0) + was2SimdI16x8ExtractLaneU(0, 1) + was2SimdI16x8ExtractLaneU(0, 2) + was2SimdI16x8ExtractLaneU(0, 3)
      mut as int64: esp_alg = 51500
      print("Algoritmo (Unsigned 16-bit Histogram Total) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
