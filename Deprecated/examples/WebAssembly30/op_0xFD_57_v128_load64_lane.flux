#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x57: v128.load64_lane
#L Secao W3C 2.0: 5.4.8 SIMD MemLane | Assinatura: [i32, v128, lane] -> [v128]
#L Algoritmo Complementar: 64-bit Scatter-Gather Hash Key Assembly
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD57V128Load64Lane) {
      print("=== Opcode 0xFD 0x57: v128.load64_lane ===")
      was2V128Zero(0)
      was2BulkMemWrite8(50, 42); was2BulkMemFill(51, 0, 7)
      was2SimdV128Load64Lane(1, 50, 0, 1)
      was2SimdV128Load64Lane(2, 50, 1, 1)
      mut as int64: esp_dir = 42
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI64x2ExtractLane(1, 1) + was2SimdI64x2ExtractLane(2, 1)
      mut as int64: esp_alg = 84
      print("Algoritmo (64-bit Scatter-Gather Hash Key Assembly) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
