#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x64: i8x16.bitmask
#L Secao W3C 2.0: 5.4.8 SIMD Test | Assinatura: [v128] -> [i32]
#L Algoritmo Complementar: SIMD memchr Parallel Pattern Search Index (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD64I8X16Bitmask) {
      print("=== Opcode 0xFD 0x64: i8x16.bitmask ===")
      was2V128SetI8(0, 0, 0)
      was2V128SetI8(0, 1, -1)
      was2V128SetI8(0, 2, 0)
      was2V128SetI8(0, 3, -1)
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
      mut as int64: esp_dir = 10
      mut as int64: obt_dir = was2SimdI8x16Bitmask(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdI8x16Splat(1, 88)
      was2V128SetI8(2, 0, 65)
      was2V128SetI8(2, 1, 66)
      was2V128SetI8(2, 2, 88)
      was2V128SetI8(2, 3, 67)
      was2V128SetI8(2, 4, 88)
      was2V128SetI8(2, 5, 65)
      was2V128SetI8(2, 6, 65)
      was2V128SetI8(2, 7, 65)
      was2V128SetI8(2, 8, 65)
      was2V128SetI8(2, 9, 65)
      was2V128SetI8(2, 10, 65)
      was2V128SetI8(2, 11, 65)
      was2V128SetI8(2, 12, 65)
      was2V128SetI8(2, 13, 65)
      was2V128SetI8(2, 14, 65)
      was2V128SetI8(2, 15, 65)
      was2SimdI8x16Eq(3, 2, 1)
      mut as int64: obt_alg = was2SimdI8x16Bitmask(3) >> 2
      mut as int64: esp_alg = 5
      print("Algoritmo (SIMD memchr Parallel Pattern Search Index (Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
