#L ==============================================================================
#L WebAssembly 1.0 Showcase 05: Controle Estruturado, br_table e select
#L Cobre Cap. 2.4.5, 2.4.1 & 4.4.8 (block, loop, if/else, br_table 0x0E e select 0x1B)
#L ==============================================================================

use Was1Intrinsics

program (Wasm10ControlBrTableAndSelect) {
      print("=== [Wasm 1.0 #05] Structured Control, br_table & select ===")
      print("br_table(0) = " + was1BrTableClassify(0))
      print("br_table(1) = " + was1BrTableClassify(1))
      print("br_table(2) = " + was1BrTableClassify(2))
      print("br_table(7) [default] = " + was1BrTableClassify(7))

      print("select_i64(777, 333, 1) = " + was1SelectI64(777, 333, 1))
      print("select_i64(777, 333, 0) = " + was1SelectI64(777, 333, 0))
      print("select_f64(6.25, 1.5, 1) = " + was1SelectF64(6.25, 1.5, 1))
      print("select_f64(6.25, 1.5, 0) = " + was1SelectF64(6.25, 1.5, 0))
}
