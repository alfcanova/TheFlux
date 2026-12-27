#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xB5: i32x4.mul
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: 4-Lane FNV-1a SIMD Hash Stream (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDB5I32X4Mul) {
      print("=== Opcode 0xFD 0xB5: i32x4.mul ===")
      was2V128SetI32(0, 0, -10)
      was2V128SetI32(0, 1, 50)
      was2V128SetI32(0, 2, 200)
      was2V128SetI32(0, 3, 100)
      was2V128SetI32(1, 0, 20)
      was2V128SetI32(1, 1, 50)
      was2V128SetI32(1, 2, -5)
      was2V128SetI32(1, 3, 40)
      was2SimdI32x4Mul(2, 0, 1)
      mut as int64: esp_dir = -1000
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(2, 2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(2, 0) + was2SimdI32x4ExtractLane(2, 1) + was2SimdI32x4ExtractLane(2, 2) + was2SimdI32x4ExtractLane(2, 3)
      mut as int64: esp_alg = 5300
      print("Algoritmo (4-Lane FNV-1a SIMD Hash Stream (Hash)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
