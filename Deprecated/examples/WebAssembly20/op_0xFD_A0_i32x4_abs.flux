#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xA0: i32x4.abs
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: L1 Path Residual Magnitude (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDA0I32X4Abs) {
      print("=== Opcode 0xFD 0xA0: i32x4.abs ===")
      was2V128SetI32(0, 0, -1000)
      was2V128SetI32(0, 1, 200)
      was2V128SetI32(0, 2, -300)
      was2V128SetI32(0, 3, 400)
      was2SimdI32x4Abs(1, 0)
      mut as int64: esp_dir = 1000
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(1, 0) + was2SimdI32x4ExtractLane(1, 1) + was2SimdI32x4ExtractLane(1, 2) + was2SimdI32x4ExtractLane(1, 3)
      mut as int64: esp_alg = 1900
      print("Algoritmo (L1 Path Residual Magnitude (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
