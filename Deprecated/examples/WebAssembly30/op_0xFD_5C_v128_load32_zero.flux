#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x5C: v128.load32_zero
#L Secao W3C 2.0: 5.4.8 SIMD Mem | Assinatura: [i32] -> [v128]
#L Algoritmo Complementar: Zero-Padded 32-bit Header Load (Search Key)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD5CV128Load32Zero) {
      print("=== Opcode 0xFD 0x5C: v128.load32_zero ===")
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
      was2SimdV128Load32Zero(0, 0)
      mut as int64: esp_dir = -266405366
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(0, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: h = was2SimdI32x4ExtractLane(0, 0) + was2SimdI32x4ExtractLane(0, 1) + was2SimdI32x4ExtractLane(0, 2) + was2SimdI32x4ExtractLane(0, 3)
      mut as int64: esp_alg = -266405366
      print("Algoritmo (Zero-Padded 32-bit Header Load (Search Key)) | Esperado: " + esp_alg + " | Obtido: " + h + " | Confere: " + (h == esp_alg))
}
