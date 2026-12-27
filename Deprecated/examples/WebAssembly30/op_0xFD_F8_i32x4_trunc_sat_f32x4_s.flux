#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xF8: i32x4.trunc_sat_f32x4_s
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Saturating 4-Lane Float-to-Grid Quantization (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDF8I32X4TruncSatF32X4S) {
      print("=== Opcode 0xFD 0xF8: i32x4.trunc_sat_f32x4_s ===")
      was2V128SetF32(0, 0, -12.9)
      was2V128SetF32(0, 1, 45.8)
      was2V128SetF32(0, 2, -5.0)
      was2V128SetF32(0, 3, 1000000000000.0)
      was2SimdI32x4TruncSatF32x4S(1, 0)
      mut as int64: esp_dir = 45
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(1, 0) + was2SimdI32x4ExtractLane(1, 1) + was2SimdI32x4ExtractLane(1, 2)
      mut as int64: esp_alg = 28
      print("Algoritmo (Saturating 4-Lane Float-to-Grid Quantization (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
