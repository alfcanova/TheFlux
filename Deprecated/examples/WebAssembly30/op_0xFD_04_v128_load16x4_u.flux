#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x04: v128.load16x4_u
#L Secao W3C 2.0: 5.4.8 SIMD Mem | Assinatura: [i32] -> [v128]
#L Algoritmo Complementar: 16-to-32 PCM Unpack + Energy Search
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD04V128Load16X4U) {
      print("=== Opcode 0xFD 0x04: v128.load16x4_u ===")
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
      was2SimdV128Load16x4U(0, 0)
      mut as int64: esp_dir = 61470
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(0, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: h = was2SimdI32x4ExtractLane(0, 0) + was2SimdI32x4ExtractLane(0, 1) + was2SimdI32x4ExtractLane(0, 2) + was2SimdI32x4ExtractLane(0, 3)
      mut as int64: esp_alg = 233120
      print("Algoritmo (16-to-32 PCM Unpack + Energy Search) | Esperado: " + esp_alg + " | Obtido: " + h + " | Confere: " + (h == esp_alg))
}
