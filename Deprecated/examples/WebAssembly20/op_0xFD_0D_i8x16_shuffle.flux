#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x0D: i8x16.shuffle
#L Secao W3C 2.0: 5.4.8 SIMD Shuffle | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: SIMD Bitonic Compare-Exchange Stage & 4x4 Transpose Permutation (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD0DI8X16Shuffle) {
      print("=== Opcode 0xFD 0x0D: i8x16.shuffle ===")
      was2V128SetI8(0, 0, 40)
      was2V128SetI8(0, 1, 10)
      was2V128SetI8(0, 2, 80)
      was2V128SetI8(0, 3, 20)
      was2V128SetI8(0, 4, 1)
      was2V128SetI8(0, 5, 2)
      was2V128SetI8(0, 6, 3)
      was2V128SetI8(0, 7, 4)
      was2V128SetI8(0, 8, 5)
      was2V128SetI8(0, 9, 6)
      was2V128SetI8(0, 10, 7)
      was2V128SetI8(0, 11, 8)
      was2V128SetI8(0, 12, 9)
      was2V128SetI8(0, 13, 11)
      was2V128SetI8(0, 14, 12)
      was2V128SetI8(0, 15, 13)
      was2V128SetI8(1, 0, 30)
      was2V128SetI8(1, 1, 50)
      was2V128SetI8(1, 2, 15)
      was2V128SetI8(1, 3, 60)
      was2V128SetI8(1, 4, 0)
      was2V128SetI8(1, 5, 0)
      was2V128SetI8(1, 6, 0)
      was2V128SetI8(1, 7, 0)
      was2V128SetI8(1, 8, 0)
      was2V128SetI8(1, 9, 0)
      was2V128SetI8(1, 10, 0)
      was2V128SetI8(1, 11, 0)
      was2V128SetI8(1, 12, 0)
      was2V128SetI8(1, 13, 0)
      was2V128SetI8(1, 14, 0)
      was2V128SetI8(1, 15, 0)
      was2SimdI8x16Shuffle(2, 0, 1, "1,0,16,3,18,2,17,19,4,5,6,7,8,9,10,11")
      mut as int64: esp_dir = 30
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneU(2, 2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      #L Algoritmo: rede de ordenacao SIMD (shuffle + i8x16.min_u / max_u compare-exchange 2-etapas)
      was2SimdI8x16Shuffle(3, 0, 0, "1,0,3,2,4,5,6,7,8,9,10,11,12,13,14,15")
      was2SimdI8x16MinU(4, 0, 3); was2SimdI8x16MaxU(5, 0, 3)
      was2SimdI8x16Shuffle(6, 4, 5, "0,17,2,19,4,5,6,7,8,9,10,11,12,13,14,15")
      mut as int64: out_pack = was2SimdI8x16ExtractLaneU(6, 0) * 1000000 + was2SimdI8x16ExtractLaneU(6, 1) * 10000 + was2SimdI8x16ExtractLaneU(6, 2) * 100 + was2SimdI8x16ExtractLaneU(6, 3)
      print("Algoritmo (SIMD Pairwise Sort Network) | Esperado: 10402080 | Obtido: " + out_pack + " | Confere: " + (out_pack == 10402080))
}
