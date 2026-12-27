#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xC3: i64x2.all_true
#L Secao W3C 2.0: 5.4.8 SIMD Test | Assinatura: [v128] -> [i32]
#L Algoritmo Complementar: 2-Lane 64-bit Key Presence Verification
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDC3I64X2AllTrue) {
      print("=== Opcode 0xFD 0xC3: i64x2.all_true ===")
      was2V128SetI64(0, 0, 100)
      was2V128SetI64(0, 1, 200)
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was2SimdI64x2AllTrue(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2V128SetI64(1, 0, 100)
      was2V128SetI64(1, 1, 0)
      mut as int64: obt_alg = was2SimdI64x2AllTrue(0) - was2SimdI64x2AllTrue(1)
      mut as int64: esp_alg = 1
      print("Algoritmo (2-Lane 64-bit Key Presence Verification) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
