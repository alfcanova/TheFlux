#L ==============================================================================
#L WebAssembly 3.0 Opcode 0x13: return_call_indirect
#L Categoria: Tail Calls W3C 3.0 | Algoritmo: Maquina de Estados Trampolinada em Tabela64 (path/FSM)
#L ==============================================================================

use Was3Intrinsics

program (Op0x13ReturnCallIndirect) {
      print("=== Opcode 0x13: return_call_indirect ===")

      #L [1] Conferencia direta do opcode return_call_indirect
      mut as int64: esp_dir = 24
      mut as int64: obt_dir = was3TailCallIndirect(0, 4, 10)
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Maquina de Estados Trampolinada em Tabela64 (path/FSM)
      mut as int64: c1 = was3TailCallIndirect(0, 6, 0)
      mut as int64: c2 = was3TailCallIndirect(0, 3, c1)
      mut as int64: obt_alg = was3TailCallIndirect(0, 5, c2)
      mut as int64: esp_alg = 59
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (FSM Indirect Tail Path) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
