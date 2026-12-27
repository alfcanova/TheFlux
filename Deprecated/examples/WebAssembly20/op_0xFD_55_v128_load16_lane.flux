#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x55: v128.load16_lane
#L Secao W3C 2.0: 5.4.8 SIMD MemLane | Assinatura: [i32, v128, lane] -> [v128]
#L Algoritmo Complementar: Sparse 16-bit Gather (CSR Edge Load)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD55V128Load16Lane) {
      print("=== Opcode 0xFD 0x55: v128.load16_lane ===")
      was2V128Zero(0)
      was2BulkMemWrite8(50, 57); was2BulkMemWrite8(51, 5)
      was2SimdV128Load16Lane(1, 50, 0, 2)
      was2SimdV128Load16Lane(2, 50, 1, 2)
      mut as int64: esp_dir = 1337
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneU(1, 2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI16x8ExtractLaneU(1, 2) + was2SimdI16x8ExtractLaneU(2, 2)
      mut as int64: esp_alg = 2674
      print("Algoritmo (Sparse 16-bit Gather (CSR Edge Load)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
