#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xA4: i32x4.bitmask
#L Secao W3C 2.0: 5.4.8 SIMD Test | Assinatura: [v128] -> [i32]
#L Algoritmo Complementar: 4-Way B-Tree Internal Node Lower-Bound Bitmask (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDA4I32X4Bitmask) {
      print("=== Opcode 0xFD 0xA4: i32x4.bitmask ===")
      was2V128SetI32(0, 0, -1)
      was2V128SetI32(0, 1, 10)
      was2V128SetI32(0, 2, -1)
      was2V128SetI32(0, 3, -1)
      mut as int64: esp_dir = 13
      mut as int64: obt_dir = was2SimdI32x4Bitmask(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdI32x4Splat(1, 25)
      was2V128SetI32(2, 0, 10)
      was2V128SetI32(2, 1, 20)
      was2V128SetI32(2, 2, 30)
      was2V128SetI32(2, 3, 40)
      was2SimdI32x4LtS(3, 2, 1)
      mut as int64: obt_alg = was2SimdI32x4Bitmask(3)
      mut as int64: esp_alg = 3
      print("Algoritmo (4-Way B-Tree Internal Node Lower-Bound Bitmask (Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
