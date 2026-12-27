#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x10: i16x8.splat
#L Secao W3C 2.0: 5.4.8 SIMD Splat | Assinatura: [scalar] -> [v128]
#L Algoritmo Complementar: UTF-16 Delimiter Broadcast (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD10I16X8Splat) {
      print("=== Opcode 0xFD 0x10: i16x8.splat ===")
      was2SimdI16x8Splat(0, -320)
      mut as int64: esp_dir = -320
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneS(0, 7)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: acc = 0; mut as int64: k = 0
      infinite { route { k >= 4 ==> { break } _ ==> { acc = acc + was2SimdI16x8ExtractLaneS(0, k); k = k + 1 } } }
      mut as int64: esp_alg = -1280
      print("Algoritmo (UTF-16 Delimiter Broadcast (Search)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
