#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x17: i8x16.replace_lane
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, scalar, lane] -> [v128]
#L Algoritmo Complementar: Sparse CSR Row Byte Update (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD17I8X16ReplaceLane) {
      print("=== Opcode 0xFD 0x17: i8x16.replace_lane ===")
      was2V128Zero(0)
      was2SimdI8x16ReplaceLane(1, 0, 5, 99)
      mut as int64: esp_dir = 99
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneU(1, 5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdI8x16ReplaceLane(1, 1, 0, 10)
      mut as int64: obt_alg = was2SimdI8x16ExtractLaneU(1, 5) + was2SimdI8x16ExtractLaneU(1, 0)
      mut as int64: esp_alg = 109
      print("Algoritmo (Sparse CSR Row Byte Update (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
