#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x1D: i64x2.extract_lane
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, lane] -> scalar
#L Algoritmo Complementar: 64-bit Dual-Stream Prefix Reduce
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD1DI64X2ExtractLane) {
      print("=== Opcode 0xFD 0x1D: i64x2.extract_lane ===")
      was2V128SetI64(0, 0, 100000000000)
      was2V128SetI64(0, 1, -40000000000)
      mut as int64: esp_dir = -40000000000
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(0, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI64x2ExtractLane(0, 0) + was2SimdI64x2ExtractLane(0, 1)
      mut as int64: esp_alg = 60000000000
      print("Algoritmo (64-bit Dual-Stream Prefix Reduce) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
