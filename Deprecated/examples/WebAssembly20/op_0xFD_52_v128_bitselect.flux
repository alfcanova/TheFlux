#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x52: v128.bitselect
#L Secao W3C 2.0: 5.4.8 SIMD Logic | Assinatura: [v128, v128, v128] -> [v128]
#L Algoritmo Complementar: Branchless SIMD Sorting Network CMOV Stage (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD52V128Bitselect) {
      print("=== Opcode 0xFD 0x52: v128.bitselect ===")
      was2V128SetI32(0, 0, 10)
      was2V128SetI32(0, 1, 90)
      was2V128SetI32(0, 2, 20)
      was2V128SetI32(0, 3, 80)
      was2V128SetI32(1, 0, 50)
      was2V128SetI32(1, 1, 30)
      was2V128SetI32(1, 2, 70)
      was2V128SetI32(1, 3, 40)
      was2SimdI32x4LtS(2, 0, 1)
      was2SimdV128Bitselect(3, 0, 1, 2)
      mut as int64: esp_dir = 30
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(3, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: s_min = was2SimdI32x4ExtractLane(3, 0) + was2SimdI32x4ExtractLane(3, 1) + was2SimdI32x4ExtractLane(3, 2) + was2SimdI32x4ExtractLane(3, 3)
      print("Algoritmo (Branchless SIMD Sort CMOV Sum) | Esperado: 100 | Obtido: " + s_min + " | Confere: " + (s_min == 100))
}
