#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x51: v128.xor
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: BFS Frontier Bitset Step (Path / Bloom Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD51V128Xor) {
      print("=== Opcode 0xFD 0x51: v128.xor ===")
      was2V128SetI32(0, 0, 240)
      was2V128SetI32(0, 1, 60)
      was2V128SetI32(0, 2, 170)
      was2V128SetI32(0, 3, 85)
      was2V128SetI32(1, 0, 15)
      was2V128SetI32(1, 1, 240)
      was2V128SetI32(1, 2, 15)
      was2V128SetI32(1, 3, 255)
      was2SimdV128Xor(2, 0, 1)
      mut as int64: esp_dir = 255
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(2, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(2, 0) + was2SimdI32x4ExtractLane(2, 1) + was2SimdI32x4ExtractLane(2, 2) + was2SimdI32x4ExtractLane(2, 3)
      mut as int64: esp_alg = 794
      print("Algoritmo (BFS Frontier Bitset Step (Path / Bloom Hash)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
