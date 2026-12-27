#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x12: i64x2.splat
#L Secao W3C 2.0: 5.4.8 SIMD Splat | Assinatura: [scalar] -> [v128]
#L Algoritmo Complementar: Dual-Stream 64-bit Salt Broadcast (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD12I64X2Splat) {
      print("=== Opcode 0xFD 0x12: i64x2.splat ===")
      was2SimdI64x2Splat(0, -9876543210)
      mut as int64: esp_dir = -9876543210
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(0, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: acc = 0; mut as int64: k = 0
      infinite { route { k >= 2 ==> { break } _ ==> { acc = acc + was2SimdI64x2ExtractLane(0, k); k = k + 1 } } }
      mut as int64: esp_alg = -19753086420
      print("Algoritmo (Dual-Stream 64-bit Salt Broadcast (Hash)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
