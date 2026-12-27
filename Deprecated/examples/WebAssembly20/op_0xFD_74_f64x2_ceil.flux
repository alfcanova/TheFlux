#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x74: f64x2.ceil
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Double-Precision Euclidean Grid Search (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD74F64X2Ceil) {
      print("=== Opcode 0xFD 0x74: f64x2.ceil ===")
      was2V128SetF64(0, 0, 3.5)
      was2V128SetF64(0, 1, -2.5)
      was2SimdF64x2Ceil(1, 0)
      mut as float64: esp_dir = -2.0
      mut as float64: obt_dir = was2SimdF64x2ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF64x2ExtractLane(1, 0) + was2SimdF64x2ExtractLane(1, 1)
      mut as float64: esp_alg = 2.0
      print("Algoritmo (Double-Precision Euclidean Grid Search (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
