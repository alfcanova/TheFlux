#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xFC: i32x4.trunc_sat_f64x2_s_zero
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Zero-High Dual-Float Coordinate Quantizer (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDFCI32X4TruncSatF64X2SZero) {
      print("=== Opcode 0xFD 0xFC: i32x4.trunc_sat_f64x2_s_zero ===")
      was2V128SetF64(0, 0, -15.9)
      was2V128SetF64(0, 1, 120.7)
      was2SimdI32x4TruncSatF64x2SZero(1, 0)
      mut as int64: esp_dir = 120
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(1, 0) + was2SimdI32x4ExtractLane(1, 1) + was2SimdI32x4ExtractLane(1, 2) + was2SimdI32x4ExtractLane(1, 3)
      mut as int64: esp_alg = 105
      print("Algoritmo (Zero-High Dual-Float Coordinate Quantizer (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
