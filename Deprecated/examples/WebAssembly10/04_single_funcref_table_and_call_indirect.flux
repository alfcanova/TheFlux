#L ==============================================================================
#L WebAssembly 1.0 Showcase 04: Tabela Unica funcref (0x70) e call_indirect
#L Cobre Cap. 2.3.6, 4.4.8 & 5.5.12 (table <= 1 funcref, elem ativo e call_indirect)
#L ==============================================================================

use Was1Intrinsics

program (Wasm10SingleFuncrefTable) {
      print("=== [Wasm 1.0 #04] Single funcref Table & call_indirect ===")
      print("slot 0 [x*x + 1] (x=9)   = " + was1CallIndirectOp(0, 9))
      print("slot 1 [3*x + 7] (x=9)   = " + was1CallIndirectOp(1, 9))
      print("slot 2 [(x<<1)^85] (x=9) = " + was1CallIndirectOp(2, 9))

      mut as int64: acc = 0
      mut as int64: k = 0
      infinite {
            route {
                  k >= 6 ==> { break }
                  _ ==> {
                        acc = acc + was1CallIndirectOp(k % 3, k + 2)
                        k = k + 1
                  }
            }
      }
      print("polymorphic pipeline sum = " + acc)
}
