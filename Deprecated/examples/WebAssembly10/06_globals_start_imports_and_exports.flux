#L ==============================================================================
#L WebAssembly 1.0 Showcase 06: Globais, Start Function (Sec 8) e Exports (Sec 7)
#L Cobre Cap. 2.5.6, 2.5.8, 3.4.7 & 4.5.4 passo 15 (start init + global.get/set)
#L ==============================================================================

use Was1Intrinsics

program (Wasm10GlobalsAndStart) {
      print("=== [Wasm 1.0 #06] Globals, Start Section & Exports ===")
      print("start boot_magic = " + was1StartBootMagic())
      print("counter initial  = " + was1GlobalCounterGet())
      print("counter +15      = " + was1GlobalCounterAdd(15))
      print("counter +27      = " + was1GlobalCounterAdd(27))
      print("counter final    = " + was1GlobalCounterGet())
}
