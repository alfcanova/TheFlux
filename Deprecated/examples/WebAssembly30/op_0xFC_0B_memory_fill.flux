#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x0B: memory.fill
#L Secao W3C 2.0: 5.4.8 Bulk Memory | Assinatura: [i32, i32, i32] -> []
#L Algoritmo Complementar: O(1) Hash Bucket & Bloom Filter Initialization (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFC0BMemoryFill) {
      print("=== Opcode 0xFC 0x0B: memory.fill ===")
      was2BulkMemFill(200, 170, 16)
      mut as int64: esp_dir = 340
      mut as int64: obt_dir = was2BulkMemRead8(200) + was2BulkMemRead8(215)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2BulkMemFill(200, 0, 16)
      was2BulkMemWrite8(200 + (37 * 7) % 16, 1)
      was2BulkMemWrite8(200 + (91 * 7) % 16, 1)
      mut as int64: active_cnt = 0; mut as int64: i = 0
      infinite { route { i >= 16 ==> { break } _ ==> { active_cnt = active_cnt + was2BulkMemRead8(200 + i); i = i + 1 } } }
      print("Algoritmo (Bloom Filter Reset + Hash Probe) | Esperado: 2 | Obtido: " + active_cnt + " | Confere: " + (active_cnt == 2))
}
