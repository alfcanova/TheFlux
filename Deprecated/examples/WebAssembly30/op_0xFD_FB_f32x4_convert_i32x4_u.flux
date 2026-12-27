#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xFB: f32x4.convert_i32x4_u
#L Secao W3C 2.0: 5.4.8 SIMD Unary | Assinatura: [v128] -> [v128]
#L Algoritmo Complementar: Batch Integer Coordinate Conversion for k-NN Search
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDFBF32X4ConvertI32X4U) {
      print("=== Opcode 0xFD 0xFB: f32x4.convert_i32x4_u ===")
      was2V128SetI32(0, 0, -10)
      was2V128SetI32(0, 1, 20)
      was2V128SetI32(0, 2, -294967296)
      was2V128SetI32(0, 3, 50)
      was2SimdF32x4ConvertI32x4U(1, 0)
      mut as float64: esp_dir = 4000000000.0
      mut as float64: obt_dir = was2SimdF32x4ExtractLane(1, 2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: obt_alg = was2SimdF32x4ExtractLane(1, 0) + was2SimdF32x4ExtractLane(1, 1) + was2SimdF32x4ExtractLane(1, 3)
      mut as float64: esp_alg = 4294967366.0
      print("Algoritmo (Batch Integer Coordinate Conversion for k-NN Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
