#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xC0: i64x2.abs
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: L1 Path Residual Magnitude (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDC0I64X2Abs) {
      print("=== Opcode 0xFD 0xC0: i64x2.abs ===")
      was2V128SetI64(0, 0, -5000000000)
      was2V128SetI64(0, 1, 12000000000)
      was2SimdI64x2Abs(1, 0)
      mut as int64: esp_dir = 5000000000
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI64x2ExtractLane(1, 0) + was2SimdI64x2ExtractLane(1, 1)
      mut as int64: esp_alg = 17000000000
      print("Algoritmo (L1 Path Residual Magnitude (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
