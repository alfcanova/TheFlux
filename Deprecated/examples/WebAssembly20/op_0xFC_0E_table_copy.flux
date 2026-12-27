#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x0E: table.copy
#L Secao W3C 2.0: 5.4.8 Bulk Table | Assinatura: [i32, i32, i32] -> []
#L Algoritmo Complementar: Double-Buffered Routing Table Swap (table 1 -> table 0)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFC0ETableCopy) {
      print("=== Opcode 0xFC 0x0E: table.copy ===")
      was2TableFuncSet(0, 2); was2TableFuncSet(1, 1)
      was2TableFuncCopyToMain(0, 0, 2)
      mut as int64: esp_dir = 26
      mut as int64: obt_dir = was2TableMainCall(0, 5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: total = was2TableMainCall(0, 4) + was2TableMainCall(1, 4)
      print("Algoritmo (Double-Buffered Dispatch Swap) | Esperado: 36 | Obtido: " + total + " | Confere: " + (total == 36))
}
