#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x13: f32x4.splat
#L Secao W3C 2.0: 5.4.8 SIMD Splat | Assinatura: [scalar] -> [v128]
#L Algoritmo Complementar: K-Means Centroid Coordinate Splat (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD13F32X4Splat) {
      print("=== Opcode 0xFD 0x13: f32x4.splat ===")
      was2SimdF32x4Splat(0, 3.5)
      mut as float64: esp_dir = 3.5
      mut as float64: obt_dir = was2SimdF32x4ExtractLane(0, 3)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: acc = 0.0; mut as int64: k = 0
      infinite { route { k >= 4 ==> { break } _ ==> { acc = acc + was2SimdF32x4ExtractLane(0, k); k = k + 1 } } }
      mut as float64: esp_alg = 14.0
      print("Algoritmo (K-Means Centroid Coordinate Splat (Search)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
