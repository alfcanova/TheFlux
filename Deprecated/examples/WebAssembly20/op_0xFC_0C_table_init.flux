#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x0C: table.init
#L Secao W3C 2.0: 5.4.8 Bulk Table | Assinatura: [i32, i32, i32] -> []
#L Algoritmo Complementar: Passive Callback Jump-Table Initialization (Search/Dispatch)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFC0CTableInit) {
      print("=== Opcode 0xFC 0x0C: table.init ===")
      was2TableFuncInitAux(0, 0, 1)
      mut as int64: esp_dir = 37
      mut as int64: obt_dir = was2TableFuncCall(0, 10)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: acc = was2TableFuncCall(0, 4) + was2TableFuncCall(0, 8)
      print("Algoritmo (Passive Strategy Table Init) | Esperado: 50 | Obtido: " + acc + " | Confere: " + (acc == 50))
}
