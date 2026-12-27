#L ==============================================================================
#L WebAssembly 2.0 Showcase 05: Reference Types & Multiple Tables
#L Exercita 3 tabelas simultaneas no modulo:
#L   table 0 ($fn_table: funcref), table 1 ($fn_aux_table: funcref), table 2 ($ext_table: externref)
#L   table.size, table.grow, ref.null extern, ref.is_null, table.set, table.get,
#L   select (result externref) (0x1C), table.init, elem.drop, table.copy, call_indirect
#L ==============================================================================

use Was2Intrinsics

program (Wasm20RefTypesAndMultiTables) {
      print("=== WebAssembly 2.0: 05 Reference Types & Multiple Tables ===")

      #L 1. Inspecao e expansao dinamica da tabela 2 de externref (table.size 2 + table.grow 2)
      mut as int64: sz0 = was2TableExtSize()
      mut as int64: prev_sz = was2TableExtGrow(4)
      mut as int64: sz1 = was2TableExtSize()
      print("ext_table initial=" + sz0 + " prev_grow=" + prev_sz + " grown=" + sz1)

      #L 2. Checagem ref.is_null antes e depois de armazenar handles opacos externref do host
      mut as int64: n_before = was2TableExtIsNull(1)
      was2TableExtStoreId(1, 404)
      was2TableExtStoreId(5, 777)
      mut as int64: n_after = was2TableExtIsNull(1)
      mut as int64: n_slot2 = was2TableExtIsNull(2)
      print("ref.is_null(slot1) before=" + n_before + " after=" + n_after + " | slot2=" + n_slot2)

      #L 3. Selecao tipada polimorfica 0x1C: select (result externref)
      mut as int64: sel_a = was2TableExtSelectLoadId(1, 5, 1)
      mut as int64: sel_b = was2TableExtSelectLoadId(1, 5, 0)
      print("select (result externref) take_a=" + sel_a + " take_b=" + sel_b)

      #L 4. Segmento passivo de funcref -> table.init $fn_aux_table -> elem.drop -> table.copy $fn_table $fn_aux_table -> call_indirect
      mut as int64: ci_res = was2MultiTableInitAndCall(14)
      print("multi_table init+copy+call_indirect(14)=" + ci_res)
}
