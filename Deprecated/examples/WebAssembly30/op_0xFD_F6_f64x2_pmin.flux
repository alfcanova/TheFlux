#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xF6: f64x2.pmin
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: Double-Precision Slab Min/Max Filter (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDF6F64X2Pmin) {
      print("=== Opcode 0xFD 0xF6: f64x2.pmin ===")
      was2V128SetF64(0, 0, 8.0)
      was2V128SetF64(0, 1, -3.5)
      was2V128SetF64(1, 0, 2.0)
      was2V128SetF64(1, 1, -3.5)
      was2SimdF64x2Pmin(2, 0, 1)
      mut as float64: esp_dir = 2.0
      mut as float64: obt_dir = was2SimdF64x2ExtractLane(2, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF64x2ExtractLane(2, 0) + was2SimdF64x2ExtractLane(2, 1)
      mut as float64: esp_alg = -1.5
      print("Algoritmo (Double-Precision Slab Min/Max Filter (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
