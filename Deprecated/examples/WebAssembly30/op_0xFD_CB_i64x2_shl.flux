#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xCB: i64x2.shl
#L Secao W3C 2.0: 5.4.8 SIMD Shift | Assinatura: [v128, i32] -> [v128]
#L Algoritmo Complementar: 64-bit Dual-Stream Bitmix PRNG / Hash
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDCBI64X2Shl) {
      print("=== Opcode 0xFD 0xCB: i64x2.shl ===")
      was2V128SetI64(0, 0, -4096)
      was2V128SetI64(0, 1, 1024)
      was2SimdI64x2Shl(1, 0, 5)
      mut as int64: esp_dir = -131072
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdI64x2Shl(2, 1, 2)
      mut as int64: obt_alg = was2SimdI64x2ExtractLane(1, 1) + was2SimdI64x2ExtractLane(2, 1)
      mut as int64: esp_alg = 163840
      print("Algoritmo (64-bit Dual-Stream Bitmix PRNG / Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
