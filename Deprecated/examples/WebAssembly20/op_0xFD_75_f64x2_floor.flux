#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x75: f64x2.floor
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Double-Precision Euclidean Grid Search (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD75F64X2Floor) {
      print("=== Opcode 0xFD 0x75: f64x2.floor ===")
      was2V128SetF64(0, 0, 3.5)
      was2V128SetF64(0, 1, -2.5)
      was2SimdF64x2Floor(1, 0)
      mut as float64: esp_dir = -3.0
      mut as float64: obt_dir = was2SimdF64x2ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF64x2ExtractLane(1, 0) + was2SimdF64x2ExtractLane(1, 1)
      mut as float64: esp_alg = 0.0
      print("Algoritmo (Double-Precision Euclidean Grid Search (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
