#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x1E: i64x2.replace_lane
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, scalar, lane] -> [v128]
#L Algoritmo Complementar: Hash Seed Hi-Lane Injection (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD1EI64X2ReplaceLane) {
      print("=== Opcode 0xFD 0x1E: i64x2.replace_lane ===")
      was2V128Zero(0)
      was2SimdI64x2ReplaceLane(1, 0, 1, 999999999)
      mut as int64: esp_dir = 999999999
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdI64x2ReplaceLane(1, 1, 0, 10)
      mut as int64: obt_alg = was2SimdI64x2ExtractLane(1, 1) + was2SimdI64x2ExtractLane(1, 0)
      mut as int64: esp_alg = 1000000009
      print("Algoritmo (Hash Seed Hi-Lane Injection (Hash)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
