#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x4D: v128.not
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Inverted Graph Visited Bitset Complement (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD4DV128Not) {
      print("=== Opcode 0xFD 0x4D: v128.not ===")
      was2V128SetI8(0, 0, 15)
      was2V128SetI8(0, 1, 170)
      was2V128SetI8(0, 2, 0)
      was2V128SetI8(0, 3, 0)
      was2V128SetI8(0, 4, 0)
      was2V128SetI8(0, 5, 0)
      was2V128SetI8(0, 6, 0)
      was2V128SetI8(0, 7, 0)
      was2V128SetI8(0, 8, 0)
      was2V128SetI8(0, 9, 0)
      was2V128SetI8(0, 10, 0)
      was2V128SetI8(0, 11, 0)
      was2V128SetI8(0, 12, 0)
      was2V128SetI8(0, 13, 0)
      was2V128SetI8(0, 14, 0)
      was2V128SetI8(0, 15, 0)
      was2SimdV128Not(1, 0)
      mut as int64: esp_dir = 240
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneU(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI8x16ExtractLaneU(1, 0) + was2SimdI8x16ExtractLaneU(1, 1)
      mut as int64: esp_alg = 325
      print("Algoritmo (Inverted Graph Visited Bitset Complement (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
