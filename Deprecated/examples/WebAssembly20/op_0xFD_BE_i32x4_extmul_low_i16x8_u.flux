#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xBE: i32x4.extmul_low_i16x8_u
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: Widened 16x16->32 Rolling Hash / Cross-Correlation (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDBEI32X4ExtmulLowI16X8U) {
      print("=== Opcode 0xFD 0xBE: i32x4.extmul_low_i16x8_u ===")
      was2V128SetI16(0, 0, 30000)
      was2V128SetI16(0, 1, 40000)
      was2V128SetI16(0, 2, -500)
      was2V128SetI16(0, 3, 1200)
      was2V128SetI16(0, 4, 20000)
      was2V128SetI16(0, 5, 50000)
      was2V128SetI16(0, 6, -400)
      was2V128SetI16(0, 7, 600)
      was2V128SetI16(1, 0, -10)
      was2V128SetI16(1, 1, 2)
      was2V128SetI16(1, 2, 20)
      was2V128SetI16(1, 3, 5)
      was2V128SetI16(1, 4, 15)
      was2V128SetI16(1, 5, 3)
      was2V128SetI16(1, 6, -10)
      was2V128SetI16(1, 7, 8)
      was2SimdI32x4ExtmulLowI16x8U(2, 0, 1)
      mut as int64: esp_dir = 1965780000
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(2, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(2, 0) + was2SimdI32x4ExtractLane(2, 1) + was2SimdI32x4ExtractLane(2, 2) + was2SimdI32x4ExtractLane(2, 3)
      mut as int64: esp_alg = 1967166720
      print("Algoritmo (Widened 16x16->32 Rolling Hash / Cross-Correlation (Hash)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
