#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x83: i16x8.all_true
#L Secao W3C 2.0: 5.4.8 SIMD Test | Assinatura: [v128] -> [i32]
#L Algoritmo Complementar: 8-Lane All-Satisfied Path Feasibility Check
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD83I16X8AllTrue) {
      print("=== Opcode 0xFD 0x83: i16x8.all_true ===")
      was2V128SetI16(0, 0, 5)
      was2V128SetI16(0, 1, 5)
      was2V128SetI16(0, 2, 5)
      was2V128SetI16(0, 3, 5)
      was2V128SetI16(0, 4, 5)
      was2V128SetI16(0, 5, 5)
      was2V128SetI16(0, 6, 5)
      was2V128SetI16(0, 7, 5)
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was2SimdI16x8AllTrue(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2V128SetI16(1, 0, 5)
      was2V128SetI16(1, 1, 5)
      was2V128SetI16(1, 2, 5)
      was2V128SetI16(1, 3, 5)
      was2V128SetI16(1, 4, 5)
      was2V128SetI16(1, 5, 5)
      was2V128SetI16(1, 6, 5)
      was2V128SetI16(1, 7, 0)
      mut as int64: obt_alg = was2SimdI16x8AllTrue(0) - was2SimdI16x8AllTrue(1)
      mut as int64: esp_alg = 1
      print("Algoritmo (8-Lane All-Satisfied Path Feasibility Check) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
