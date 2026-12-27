#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x11: i32x4.splat
#L Secao W3C 2.0: 5.4.8 SIMD Splat | Assinatura: [scalar] -> [v128]
#L Algoritmo Complementar: 4-Way B-Tree Probe Splat (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD11I32X4Splat) {
      print("=== Opcode 0xFD 0x11: i32x4.splat ===")
      was2SimdI32x4Splat(0, 123456)
      mut as int64: esp_dir = 123456
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(0, 3)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: acc = 0; mut as int64: k = 0
      infinite { route { k >= 4 ==> { break } _ ==> { acc = acc + was2SimdI32x4ExtractLane(0, k); k = k + 1 } } }
      mut as int64: esp_alg = 493824
      print("Algoritmo (4-Way B-Tree Probe Splat (Search)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
