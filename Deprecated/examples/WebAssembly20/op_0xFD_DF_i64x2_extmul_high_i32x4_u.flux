#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xDF: i64x2.extmul_high_i32x4_u
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: 64-bit Exact Multiplicative Congruence Hash (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDDFI64X2ExtmulHighI32X4U) {
      print("=== Opcode 0xFD 0xDF: i64x2.extmul_high_i32x4_u ===")
      was2V128SetI32(0, 0, 100000)
      was2V128SetI32(0, 1, -300000)
      was2V128SetI32(0, 2, 200000)
      was2V128SetI32(0, 3, -294967296)
      was2V128SetI32(1, 0, 500)
      was2V128SetI32(1, 1, 20)
      was2V128SetI32(1, 2, -300)
      was2V128SetI32(1, 3, 2)
      was2SimdI64x2ExtmulHighI32x4U(2, 0, 1)
      mut as int64: esp_dir = 8000000000
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(2, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI64x2ExtractLane(2, 0) + was2SimdI64x2ExtractLane(2, 1)
      mut as int64: esp_alg = 859001399200000
      print("Algoritmo (64-bit Exact Multiplicative Congruence Hash (Hash)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
