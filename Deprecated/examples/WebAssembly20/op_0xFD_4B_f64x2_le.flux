#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x4B: f64x2.le
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: 2D Precision Geodesic Bound Filter (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD4BF64X2Le) {
      print("=== Opcode 0xFD 0x4B: f64x2.le ===")
      was2V128SetF64(0, 0, 8.0)
      was2V128SetF64(0, 1, -3.5)
      was2V128SetF64(1, 0, 2.0)
      was2V128SetF64(1, 1, -3.5)
      was2SimdF64x2Le(2, 0, 1)
      mut as int64: esp_dir = -1
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(2, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI64x2ExtractLane(2, 0) + was2SimdI64x2ExtractLane(2, 1)
      mut as int64: esp_alg = -1
      print("Algoritmo (2D Precision Geodesic Bound Filter (Search)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
