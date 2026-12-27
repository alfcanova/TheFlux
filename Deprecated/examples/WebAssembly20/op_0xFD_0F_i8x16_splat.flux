#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x0F: i8x16.splat
#L Secao W3C 2.0: 5.4.8 SIMD Splat | Assinatura: [scalar] -> [v128]
#L Algoritmo Complementar: Query Needle Broadcast for SIMD Scan (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD0FI8X16Splat) {
      print("=== Opcode 0xFD 0x0F: i8x16.splat ===")
      was2SimdI8x16Splat(0, 77)
      mut as int64: esp_dir = 77
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneU(0, 15)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: acc = 0; mut as int64: k = 0
      infinite { route { k >= 4 ==> { break } _ ==> { acc = acc + was2SimdI8x16ExtractLaneU(0, k); k = k + 1 } } }
      mut as int64: esp_alg = 308
      print("Algoritmo (Query Needle Broadcast for SIMD Scan (Search)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
