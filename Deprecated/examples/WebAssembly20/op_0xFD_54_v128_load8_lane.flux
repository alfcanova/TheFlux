#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x54: v128.load8_lane
#L Secao W3C 2.0: 5.4.8 SIMD MemLane | Assinatura: [i32, v128, lane] -> [v128]
#L Algoritmo Complementar: Sparse Byte Gather into Search Key Vector
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD54V128Load8Lane) {
      print("=== Opcode 0xFD 0x54: v128.load8_lane ===")
      was2V128Zero(0)
      was2BulkMemWrite8(50, 123)
      was2SimdV128Load8Lane(1, 50, 0, 5)
      was2SimdV128Load8Lane(2, 50, 1, 5)
      mut as int64: esp_dir = 123
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneU(1, 5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI8x16ExtractLaneU(1, 5) + was2SimdI8x16ExtractLaneU(2, 5)
      mut as int64: esp_alg = 246
      print("Algoritmo (Sparse Byte Gather into Search Key Vector) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
