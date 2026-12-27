#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x86: i16x8.narrow_i32x4_u
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: 32-to-16 Embedding Compression (Search Quantization)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD86I16X8NarrowI32X4U) {
      print("=== Opcode 0xFD 0x86: i16x8.narrow_i32x4_u ===")
      was2V128SetI32(0, 0, 40000)
      was2V128SetI32(0, 1, -40000)
      was2V128SetI32(0, 2, 1000)
      was2V128SetI32(0, 3, -500)
      was2V128SetI32(1, 0, 70000)
      was2V128SetI32(1, 1, -100)
      was2V128SetI32(1, 2, 200)
      was2V128SetI32(1, 3, 300)
      was2SimdI16x8NarrowI32x4U(2, 0, 1)
      mut as int64: esp_dir = 0
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneU(2, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI16x8ExtractLaneU(2, 0) + was2SimdI16x8ExtractLaneU(2, 1) + was2SimdI16x8ExtractLaneU(2, 2) + was2SimdI16x8ExtractLaneU(2, 3)
      mut as int64: esp_alg = 41000
      print("Algoritmo (32-to-16 Embedding Compression (Search Quantization)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
