#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x1C: i32x4.replace_lane
#L Secao W3C 2.0: 5.4.8 SIMD Lane | Assinatura: [v128, scalar, lane] -> [v128]
#L Algoritmo Complementar: Matrix Diagonal Vector Patch (Sort/Matrix)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD1CI32X4ReplaceLane) {
      print("=== Opcode 0xFD 0x1C: i32x4.replace_lane ===")
      was2V128Zero(0)
      was2SimdI32x4ReplaceLane(1, 0, 2, -777)
      mut as int64: esp_dir = -777
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(1, 2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdI32x4ReplaceLane(1, 1, 0, 10)
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(1, 2) + was2SimdI32x4ExtractLane(1, 0)
      mut as int64: esp_alg = -767
      print("Algoritmo (Matrix Diagonal Vector Patch (Sort/Matrix)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
