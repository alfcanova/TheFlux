#L ==============================================================================
#L WebAssembly 2.0 Opcode 0x1C: select (result <t>)
#L Secao W3C 2.0: 5.4.3 Parametric | Assinatura: [t, t, i32] -> [t]
#L Algoritmo Complementar: Dijkstra Branchless Edge Relaxation & Strategy Dispatch (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0x1CSelectT) {
      print("=== Opcode 0x1C: select (result <t>) ===")
      mut as int64: esp_dir = 37
      mut as int64: obt_dir = was2SelectFuncCall(0, 6)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      #L Algoritmo: relaxamento branchless de arestas de caminho minimo usando select_t (i64 + funcref)
      mut as list of data: cand = [18, 11, 14, 7, 9]
      mut as int64: best = 999
      mut as int64: k = 1
      infinite { route { k > 5 ==> { break } _ ==> { mut as int64: c = cand[k] as int64; mut as int64: take = 0; route { c < best ==> { take = 1 } _ ==> {} }; best = was2SelectI64(c, best, take); k = k + 1 } } }
      mut as int64: esp_alg = 28
      mut as int64: obt_alg = was2SelectFuncCall(1, best)
      print("Algoritmo (Branchless Path Relaxation + Dispatch) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
