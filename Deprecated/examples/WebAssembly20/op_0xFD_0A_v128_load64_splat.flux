#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x0A: v128.load64_splat
#L Secao W3C 2.0: 5.4.8 SIMD Mem | Assinatura: [i32] -> [v128]
#L Algoritmo Complementar: Broadcast 64-bit Hash Seed Across Dual Lanes (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD0AV128Load64Splat) {
      print("=== Opcode 0xFD 0x0A: v128.load64_splat ===")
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
      was2SimdV128Load64Splat(0, 0)
      mut as int64: esp_dir = -4015279906419181046
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(0, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: h = was2SimdI64x2ExtractLane(0, 0) ^ was2SimdI64x2ExtractLane(0, 1)
      mut as int64: esp_alg = 0
      print("Algoritmo (Broadcast 64-bit Hash Seed Across Dual Lanes (Hash)) | Esperado: " + esp_alg + " | Obtido: " + h + " | Confere: " + (h == esp_alg))
}
