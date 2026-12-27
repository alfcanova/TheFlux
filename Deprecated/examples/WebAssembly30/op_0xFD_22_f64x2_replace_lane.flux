#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x22: f64x2.replace_lane
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, scalar, lane] -> [v128]
#L Algoritmo Complementar: Diagonal Matrix Scaling Patch (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD22F64X2ReplaceLane) {
      print("=== Opcode 0xFD 0x22: f64x2.replace_lane ===")
      was2V128Zero(0)
      was2SimdF64x2ReplaceLane(1, 0, 1, 12.25)
      mut as float64: esp_dir = 12.25
      mut as float64: obt_dir = was2SimdF64x2ExtractLane(1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdF64x2ReplaceLane(1, 1, 0, 10.0)
      mut as float64: obt_alg = was2SimdF64x2ExtractLane(1, 1) + was2SimdF64x2ExtractLane(1, 0)
      mut as float64: esp_alg = 22.25
      print("Algoritmo (Diagonal Matrix Scaling Patch (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
