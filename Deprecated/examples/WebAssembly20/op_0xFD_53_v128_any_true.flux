#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x53: v128.any_true
#L Secao W3C 2.0: 5.4.8 SIMD Test | Assinatura: [v128] -> [i32]
#L Algoritmo Complementar: Parallel Non-Zero Match Probe (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD53V128AnyTrue) {
      print("=== Opcode 0xFD 0x53: v128.any_true ===")
      was2V128SetI8(0, 0, 0)
      was2V128SetI8(0, 1, 0)
      was2V128SetI8(0, 2, 0)
      was2V128SetI8(0, 3, 0)
      was2V128SetI8(0, 4, 0)
      was2V128SetI8(0, 5, 0)
      was2V128SetI8(0, 6, 0)
      was2V128SetI8(0, 7, 0)
      was2V128SetI8(0, 8, 0)
      was2V128SetI8(0, 9, 0)
      was2V128SetI8(0, 10, 1)
      was2V128SetI8(0, 11, 0)
      was2V128SetI8(0, 12, 0)
      was2V128SetI8(0, 13, 0)
      was2V128SetI8(0, 14, 0)
      was2V128SetI8(0, 15, 0)
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was2SimdV128AnyTrue(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2V128SetI32(1, 0, 0)
      was2V128SetI32(1, 1, 0)
      was2V128SetI32(1, 2, 0)
      was2V128SetI32(1, 3, 0)
      mut as int64: obt_alg = was2SimdV128AnyTrue(0) - was2SimdV128AnyTrue(1)
      mut as int64: esp_alg = 1
      print("Algoritmo (Parallel Non-Zero Match Probe (Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
