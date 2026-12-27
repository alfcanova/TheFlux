#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x72: i8x16.sub_sat_s
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: 16-Pixel DSP & Distance Transform (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD72I8X16SubSatS) {
      print("=== Opcode 0xFD 0x72: i8x16.sub_sat_s ===")
      was2V128SetI8(0, 0, -100)
      was2V128SetI8(0, 1, 200)
      was2V128SetI8(0, 2, 10)
      was2V128SetI8(0, 3, 50)
      was2V128SetI8(0, 4, 1)
      was2V128SetI8(0, 5, 1)
      was2V128SetI8(0, 6, 1)
      was2V128SetI8(0, 7, 1)
      was2V128SetI8(0, 8, 1)
      was2V128SetI8(0, 9, 1)
      was2V128SetI8(0, 10, 1)
      was2V128SetI8(0, 11, 1)
      was2V128SetI8(0, 12, 1)
      was2V128SetI8(0, 13, 1)
      was2V128SetI8(0, 14, 1)
      was2V128SetI8(0, 15, 1)
      was2V128SetI8(1, 0, -80)
      was2V128SetI8(1, 1, 55)
      was2V128SetI8(1, 2, 21)
      was2V128SetI8(1, 3, 50)
      was2V128SetI8(1, 4, 2)
      was2V128SetI8(1, 5, 2)
      was2V128SetI8(1, 6, 2)
      was2V128SetI8(1, 7, 2)
      was2V128SetI8(1, 8, 2)
      was2V128SetI8(1, 9, 2)
      was2V128SetI8(1, 10, 2)
      was2V128SetI8(1, 11, 2)
      was2V128SetI8(1, 12, 2)
      was2V128SetI8(1, 13, 2)
      was2V128SetI8(1, 14, 2)
      was2V128SetI8(1, 15, 2)
      was2SimdI8x16SubSatS(2, 0, 1)
      mut as int64: esp_dir = -111
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneS(2, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI8x16ExtractLaneS(2, 0) + was2SimdI8x16ExtractLaneS(2, 1) + was2SimdI8x16ExtractLaneS(2, 2) + was2SimdI8x16ExtractLaneS(2, 3)
      mut as int64: esp_alg = -142
      print("Algoritmo (16-Pixel DSP & Distance Transform (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
