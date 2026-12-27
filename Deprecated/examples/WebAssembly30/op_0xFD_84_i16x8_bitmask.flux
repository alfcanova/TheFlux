#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x84: i16x8.bitmask
#L Secao W3C 2.0: 5.4.8 SIMD Test | Assinatura: [v128] -> [i32]
#L Algoritmo Complementar: 8-Lane UTF-16 Search Mask Reduction
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD84I16X8Bitmask) {
      print("=== Opcode 0xFD 0x84: i16x8.bitmask ===")
      was2V128SetI16(0, 0, -1)
      was2V128SetI16(0, 1, 0)
      was2V128SetI16(0, 2, -1)
      was2V128SetI16(0, 3, 0)
      was2V128SetI16(0, 4, 0)
      was2V128SetI16(0, 5, 0)
      was2V128SetI16(0, 6, 0)
      was2V128SetI16(0, 7, 0)
      mut as int64: esp_dir = 5
      mut as int64: obt_dir = was2SimdI16x8Bitmask(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI16x8Bitmask(0)
      mut as int64: esp_alg = 5
      print("Algoritmo (8-Lane UTF-16 Search Mask Reduction) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
