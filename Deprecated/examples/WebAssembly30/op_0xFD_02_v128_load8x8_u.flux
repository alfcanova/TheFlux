#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x02: v128.load8x8_u
#L Secao W3C 2.0: 5.4.8 SIMD Mem | Assinatura: [i32] -> [v128]
#L Algoritmo Complementar: 8-to-16 Widening Pixel Load + Histogram Sum
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD02V128Load8X8U) {
      print("=== Opcode 0xFD 0x02: v128.load8x8_u ===")
      was2BulkMemWrite8(0, 10)
      was2BulkMemWrite8(1, 250)
      was2BulkMemWrite8(2, 30)
      was2BulkMemWrite8(3, 240)
      was2BulkMemWrite8(4, 50)
      was2BulkMemWrite8(5, 220)
      was2BulkMemWrite8(6, 70)
      was2BulkMemWrite8(7, 200)
      was2BulkMemWrite8(8, 90)
      was2BulkMemWrite8(9, 180)
      was2BulkMemWrite8(10, 110)
      was2BulkMemWrite8(11, 160)
      was2BulkMemWrite8(12, 130)
      was2BulkMemWrite8(13, 140)
      was2BulkMemWrite8(14, 150)
      was2BulkMemWrite8(15, 120)
      was2SimdV128Load8x8U(0, 0)
      mut as int64: esp_dir = 250
      mut as int64: obt_dir = was2SimdI16x8ExtractLaneS(0, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: h = 0; mut as int64: k = 0; infinite { route { k >= 8 ==> { break } _ ==> { h = h + was2V128GetS16(0, k); k = k + 1 } } }
      mut as int64: esp_alg = 1070
      print("Algoritmo (8-to-16 Widening Pixel Load + Histogram Sum) | Esperado: " + esp_alg + " | Obtido: " + h + " | Confere: " + (h == esp_alg))
}
