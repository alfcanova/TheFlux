#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x1A: i16x8.replace_lane
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, scalar, lane] -> [v128]
#L Algoritmo Complementar: Sparse Distance Slot Update (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD1AI16X8ReplaceLane) {
      print("=== Opcode 0xFD 0x1A: i16x8.replace_lane ===")
      was2V128Zero(0)
      was2SimdI16x8ReplaceLane(1, 0, 3, 1234)
      mut as int64: esp_dir = 1234
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneS(1, 3)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdI16x8ReplaceLane(1, 1, 0, 10)
      mut as int64: obt_alg = was2SimdI16x8ExtractLaneS(1, 3) + was2SimdI16x8ExtractLaneS(1, 0)
      mut as int64: esp_alg = 1244
      print("Algoritmo (Sparse Distance Slot Update (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
