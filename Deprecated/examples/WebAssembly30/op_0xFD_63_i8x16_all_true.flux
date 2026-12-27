#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x63: i8x16.all_true
#L Secao W3C 2.0: 5.4.8 SIMD Test | Assinatura: [v128] -> [i32]
#L Algoritmo Complementar: 16-Way Exact String Region Verification (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD63I8X16AllTrue) {
      print("=== Opcode 0xFD 0x63: i8x16.all_true ===")
      was2V128SetI8(0, 0, 1)
      was2V128SetI8(0, 1, 1)
      was2V128SetI8(0, 2, 1)
      was2V128SetI8(0, 3, 1)
      was2V128SetI8(0, 4, 1)
      was2V128SetI8(0, 5, 1)
      was2V128SetI8(0, 6, 1)
      was2V128SetI8(0, 7, 1)
      was2V128SetI8(0, 8, 1)
      was2V128SetI8(0, 9, 1)
      was2V128SetI8(0, 10, 1)
      was2V128SetI8(0, 11, 1)
      was2V128SetI8(0, 12, 1)
      was2V128SetI8(0, 13, 1)
      was2V128SetI8(0, 14, 1)
      was2V128SetI8(0, 15, 1)
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was2SimdI8x16AllTrue(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2V128SetI8(1, 0, 1)
      was2V128SetI8(1, 1, 1)
      was2V128SetI8(1, 2, 1)
      was2V128SetI8(1, 3, 1)
      was2V128SetI8(1, 4, 1)
      was2V128SetI8(1, 5, 1)
      was2V128SetI8(1, 6, 1)
      was2V128SetI8(1, 7, 1)
      was2V128SetI8(1, 8, 1)
      was2V128SetI8(1, 9, 1)
      was2V128SetI8(1, 10, 1)
      was2V128SetI8(1, 11, 1)
      was2V128SetI8(1, 12, 1)
      was2V128SetI8(1, 13, 1)
      was2V128SetI8(1, 14, 1)
      was2V128SetI8(1, 15, 0)
      mut as int64: obt_alg = was2SimdI8x16AllTrue(0) - was2SimdI8x16AllTrue(1)
      mut as int64: esp_alg = 1
      print("Algoritmo (16-Way Exact String Region Verification (Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
