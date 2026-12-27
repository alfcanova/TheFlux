#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x11: table.fill
#L Secao W3C 2.0: 5.4.8 Bulk Table | Assinatura: [i32, reftype, i32] -> []
#L Algoritmo Complementar: Batch Strategy Provisioning & Tombstone Sweep
#L ==============================================================================

use Was2Intrinsics

program (Op0xFC11TableFill) {
      print("=== Opcode 0xFC 0x11: table.fill ===")
      was2TableFuncFill(1, 3, 2)
      mut as int64: esp_dir = 26
      mut as int64: obt_dir = was2TableFuncCall(3, 5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2TableFuncFill(2, 2, 0)
      mut as int64: non_null = (1 - was2TableFuncGetIsNull(1)) + (1 - was2TableFuncGetIsNull(2)) + (1 - was2TableFuncGetIsNull(3))
      print("Algoritmo (Batch Fill + Tombstone Clear) | Esperado: 1 | Obtido: " + non_null + " | Confere: " + (non_null == 1))
}
