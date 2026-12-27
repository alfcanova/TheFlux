#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x1B: i32x4.extract_lane
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, lane] -> scalar
#L Algoritmo Complementar: 4-Lane Hash Digest Word Mix (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD1BI32X4ExtractLane) {
      print("=== Opcode 0xFD 0x1B: i32x4.extract_lane ===")
      was2V128SetI32(0, 0, -100)
      was2V128SetI32(0, 1, 2500)
      was2V128SetI32(0, 2, -400)
      was2V128SetI32(0, 3, 1000)
      mut as int64: esp_dir = 2500
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(0, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(0, 0) ^ was2SimdI32x4ExtractLane(0, 1) ^ was2SimdI32x4ExtractLane(0, 2) ^ was2SimdI32x4ExtractLane(0, 3)
      mut as int64: esp_alg = 3008
      print("Algoritmo (4-Lane Hash Digest Word Mix (Hash)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
