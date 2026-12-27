#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x14: f64x2.splat
#L Secao W3C 2.0: 5.4.8 SIMD Splat | Assinatura: [scalar] -> [v128]
#L Algoritmo Complementar: 2D Distance Origin Offset Broadcast (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD14F64X2Splat) {
      print("=== Opcode 0xFD 0x14: f64x2.splat ===")
      was2SimdF64x2Splat(0, -2.25)
      mut as float64: esp_dir = -2.25
      mut as float64: obt_dir = was2SimdF64x2ExtractLane(0, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: acc = 0.0; mut as int64: k = 0
      infinite { route { k >= 2 ==> { break } _ ==> { acc = acc + was2SimdF64x2ExtractLane(0, k); k = k + 1 } } }
      mut as float64: esp_alg = -4.5
      print("Algoritmo (2D Distance Origin Offset Broadcast (Path)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
