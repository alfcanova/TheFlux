#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x0A: memory.copy
#L Secao W3C 2.0: 5.4.8 Bulk Memory | Assinatura: [i32, i32, i32] -> []
#L Algoritmo Complementar: Sorted Array Gap-Buffer Right-Shift Insertion (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFC0AMemoryCopy) {
      print("=== Opcode 0xFC 0x0A: memory.copy ===")
      was2BulkMemWrite8(64, 10); was2BulkMemWrite8(65, 30); was2BulkMemWrite8(66, 50); was2BulkMemWrite8(67, 70)
      was2BulkMemCopy(65, 64, 4)
      was2BulkMemWrite8(64, 5)
      mut as int64: esp_dir = 510305070
      mut as int64: obt_dir = was2BulkMemRead8(64) * 100000000 + was2BulkMemRead8(65) * 1000000 + was2BulkMemRead8(66) * 10000 + was2BulkMemRead8(67) * 100 + was2BulkMemRead8(68)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: mono = 1; mut as int64: k = 0
      infinite { route { k >= 4 ==> { break } _ ==> { route { was2BulkMemRead8(64 + k) > was2BulkMemRead8(65 + k) ==> { mono = 0 } _ ==> {} }; k = k + 1 } } }
      print("Algoritmo (Sorted Gap-Buffer Overlap Insert) | Esperado: 1 | Obtido: " + mono + " | Confere: " + (mono == 1))
}
