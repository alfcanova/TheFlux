#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x11: call_indirect
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: [t1* i32] -> [t2*]
#L Algoritmo Complementar: Polymorphic Strategy Pipeline
#L ==============================================================================

use Was1Intrinsics

function (hashPipelineIndirect) (as list of data: xs) as int64 {
      mut as int64: h = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite {
            route {
                  i > n ==> { break }
                  _ ==> {
                        mut as int64: slot = (i - 1) % 3
                        h = h + was1CallIndirectOp(slot, xs[i] as int64)
                        i = i + 1
                  }
            }
      }
      emit(nice, h, "ok")
}

program (Op0x11CallIndirect) {
      print("=== Opcode 0x11: call_indirect (Indirect Table Call) ===")
      mut as int64: esp_dir = 82
      mut as int64: obt_dir = was1CallIndirectOp(0, 9)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as list of data: items = [4, 5, 6]
      mut as int64: esp_alg = 128
      mut as int64: obt_alg = hashPipelineIndirect(items)
      print("Algoritmo (Polymorphic Hash Dispatch) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
