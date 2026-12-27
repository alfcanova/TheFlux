#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x8F: i16x8.add_sat_s
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: 8-Lane Bellman-Ford Shortest Path Step (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD8FI16X8AddSatS) {
      print("=== Opcode 0xFD 0x8F: i16x8.add_sat_s ===")
      was2V128SetI16(0, 0, 16384)
      was2V128SetI16(0, 1, -32768)
      was2V128SetI16(0, 2, -25536)
      was2V128SetI16(0, 3, -50)
      was2V128SetI16(0, 4, 1)
      was2V128SetI16(0, 5, 1)
      was2V128SetI16(0, 6, 1)
      was2V128SetI16(0, 7, 1)
      was2V128SetI16(1, 0, 16384)
      was2V128SetI16(1, 1, -32768)
      was2V128SetI16(1, 2, 1000)
      was2V128SetI16(1, 3, -50)
      was2V128SetI16(1, 4, 2)
      was2V128SetI16(1, 5, 2)
      was2V128SetI16(1, 6, 2)
      was2V128SetI16(1, 7, 2)
      was2SimdI16x8AddSatS(2, 0, 1)
      mut as int64: esp_dir = -24536
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneS(2, 2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI16x8ExtractLaneS(2, 0) + was2SimdI16x8ExtractLaneS(2, 1) + was2SimdI16x8ExtractLaneS(2, 2) + was2SimdI16x8ExtractLaneS(2, 3)
      mut as int64: esp_alg = -24637
      print("Algoritmo (8-Lane Bellman-Ford Shortest Path Step (Path)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
