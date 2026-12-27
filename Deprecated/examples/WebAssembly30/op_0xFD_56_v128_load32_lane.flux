#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x56: v128.load32_lane
#L Secao W3C 2.0: 5.4.8 SIMD MemLane | Assinatura: [i32, v128, lane] -> [v128]
#L Algoritmo Complementar: CSR 32-bit Graph Edge Gather (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD56V128Load32Lane) {
      print("=== Opcode 0xFD 0x56: v128.load32_lane ===")
      was2V128Zero(0)
      was2BulkMemWrite8(50, 100); was2BulkMemWrite8(51, 0); was2BulkMemWrite8(52, 0); was2BulkMemWrite8(53, 0)
      was2SimdV128Load32Lane(1, 50, 0, 1)
      was2SimdV128Load32Lane(2, 50, 1, 1)
      mut as int64: esp_dir = 100
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(1, 1) + was2SimdI32x4ExtractLane(2, 1)
      mut as int64: esp_alg = 200
      print("Algoritmo (CSR 32-bit Graph Edge Gather (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
