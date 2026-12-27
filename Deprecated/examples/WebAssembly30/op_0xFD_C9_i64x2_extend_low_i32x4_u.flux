#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xC9: i64x2.extend_low_i32x4_u
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: 32-to-64 Pointer Widening (B-Tree Node Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDC9I64X2ExtendLowI32X4U) {
      print("=== Opcode 0xFD 0xC9: i64x2.extend_low_i32x4_u ===")
      was2V128SetI32(0, 0, -100)
      was2V128SetI32(0, 1, 200)
      was2V128SetI32(0, 2, -300)
      was2V128SetI32(0, 3, 400)
      was2SimdI64x2ExtendLowI32x4U(1, 0)
      mut as int64: esp_dir = 4294967196
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI64x2ExtractLane(1, 0) + was2SimdI64x2ExtractLane(1, 1)
      mut as int64: esp_alg = 4294967396
      print("Algoritmo (32-to-64 Pointer Widening (B-Tree Node Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
