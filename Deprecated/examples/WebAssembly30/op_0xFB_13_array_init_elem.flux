#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x13: array.init_elem
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Troca em Lote de Handlers de Transicao em Automato (path/FSM)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB13ArrayInitElem) {
      print("=== Opcode 0xFB 0x13: array.init_elem ===")

      #L [1] Conferencia direta do opcode array.init_elem
      mut as int64: fa = was3GcArrNewElem(0, 2)
      mut as int64: _ie = was3GcArrInitElem(fa, 0, 1, 2)
      mut as int64: obt_dir = was3GcFnArrCall(fa, 0, 6)
      mut as int64: esp_dir = 37
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Troca em Lote de Handlers de Transicao em Automato (path/FSM)
      mut as int64: fsm = was3GcArrNewElem(0, 2)
      mut as int64: s = was3GcFnArrCall(fsm, 0, 4)
      mut as int64: _sw = was3GcArrInitElem(fsm, 0, 1, 1)
      mut as int64: obt_alg = was3GcFnArrCall(fsm, 0, s)
      mut as int64: esp_alg = 65
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (FSM Elem Init Swap) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
