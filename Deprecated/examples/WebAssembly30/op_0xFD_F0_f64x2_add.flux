#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xF0: f64x2.add
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: 2D A* Euclidean Path Metric
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDF0F64X2Add) {
      print("=== Opcode 0xFD 0xF0: f64x2.add ===")
      was2V128SetF64(0, 0, 8.0)
      was2V128SetF64(0, 1, -3.5)
      was2V128SetF64(1, 0, 2.0)
      was2V128SetF64(1, 1, -3.5)
      was2SimdF64x2Add(2, 0, 1)
      mut as float64: esp_dir = 10.0
      mut as float64: obt_dir = was2SimdF64x2ExtractLane(2, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF64x2ExtractLane(2, 0) + was2SimdF64x2ExtractLane(2, 1)
      mut as float64: esp_alg = 3.0
      print("Algoritmo (2D A* Euclidean Path Metric) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
