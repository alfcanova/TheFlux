#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xA3: i32x4.all_true
#L Secao W3C 2.0: 5.4.8 SIMD Test | Assinatura: [v128] -> [i32]
#L Algoritmo Complementar: 4-Lane Invariant Barrier Passed Check (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDA3I32X4AllTrue) {
      print("=== Opcode 0xFD 0xA3: i32x4.all_true ===")
      was2V128SetI32(0, 0, 1)
      was2V128SetI32(0, 1, 2)
      was2V128SetI32(0, 2, 3)
      was2V128SetI32(0, 3, 4)
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was2SimdI32x4AllTrue(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2V128SetI32(1, 0, 1)
      was2V128SetI32(1, 1, 2)
      was2V128SetI32(1, 2, 0)
      was2V128SetI32(1, 3, 4)
      mut as int64: obt_alg = was2SimdI32x4AllTrue(0) - was2SimdI32x4AllTrue(1)
      mut as int64: esp_alg = 1
      print("Algoritmo (4-Lane Invariant Barrier Passed Check (Sort)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
