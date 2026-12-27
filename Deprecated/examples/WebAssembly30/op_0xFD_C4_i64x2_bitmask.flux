#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xC4: i64x2.bitmask
#L Secao W3C 2.0: 5.4.8 SIMD Test | Assinatura: [v128] -> [i32]
#L Algoritmo Complementar: 2-Lane 64-bit Comparison Sign Masking (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDC4I64X2Bitmask) {
      print("=== Opcode 0xFD 0xC4: i64x2.bitmask ===")
      was2V128SetI64(0, 0, -1)
      was2V128SetI64(0, 1, 5)
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was2SimdI64x2Bitmask(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2V128SetI64(1, 0, 10)
      was2V128SetI64(1, 1, -5)
      mut as int64: obt_alg = was2SimdI64x2Bitmask(1)
      mut as int64: esp_alg = 2
      print("Algoritmo (2-Lane 64-bit Comparison Sign Masking (Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
