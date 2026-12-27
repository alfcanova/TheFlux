#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x65: i8x16.narrow_i16x8_s
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: Quantized INT8 Tensor Packing (Search Index Serialization)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD65I8X16NarrowI16X8S) {
      print("=== Opcode 0xFD 0x65: i8x16.narrow_i16x8_s ===")
      was2V128SetI16(0, 0, 300)
      was2V128SetI16(0, 1, -200)
      was2V128SetI16(0, 2, 50)
      was2V128SetI16(0, 3, 130)
      was2V128SetI16(0, 4, 0)
      was2V128SetI16(0, 5, 0)
      was2V128SetI16(0, 6, 0)
      was2V128SetI16(0, 7, 0)
      was2V128SetI16(1, 0, -10)
      was2V128SetI16(1, 1, 500)
      was2V128SetI16(1, 2, -150)
      was2V128SetI16(1, 3, 10)
      was2V128SetI16(1, 4, 0)
      was2V128SetI16(1, 5, 0)
      was2V128SetI16(1, 6, 0)
      was2V128SetI16(1, 7, 0)
      was2SimdI8x16NarrowI16x8S(2, 0, 1)
      mut as int64: esp_dir = -128
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneS(2, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI8x16ExtractLaneS(2, 0) + was2SimdI8x16ExtractLaneS(2, 1) + was2SimdI8x16ExtractLaneS(2, 2) + was2SimdI8x16ExtractLaneS(2, 3)
      mut as int64: esp_alg = 176
      print("Algoritmo (Quantized INT8 Tensor Packing (Search Index Serialization)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
