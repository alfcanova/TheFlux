#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x0D: elem.drop
#L Secao W3C 2.0: 5.4.8 Bulk Table | Assinatura: [] -> []
#L Algoritmo Complementar: Plugin Segment Release After Jump-Table Materialization
#L ==============================================================================

use Was2Intrinsics

program (Op0xFC0DElemDrop) {
      print("=== Opcode 0xFC 0x0D: elem.drop ===")
      was2TableFuncInitAux(1, 0, 1)
      mut as int64: dropped = was2ElemDropPassive()
      print("Direto    | Esperado: 1 | Obtido: " + dropped + " | Confere: " + (dropped == 1))
      mut as int64: obt_alg = was2TableFuncCall(1, 9)
      print("Algoritmo (Elem Init-then-Drop Safety) | Esperado: 34 | Obtido: " + obt_alg + " | Confere: " + (obt_alg == 34))
}
