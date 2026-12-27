#L ==============================================================================
#L WebAssembly 3.0 Opcode 0x15: return_call_ref
#L Categoria: Typed Function References & Tail Calls W3C 3.0 | Algoritmo: Cadeia de Hashing CPS Continuo em O(1) Pilha (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0x15ReturnCallRef) {
      print("=== Opcode 0x15: return_call_ref ===")

      #L [1] Conferencia direta do opcode return_call_ref
      mut as int64: esp_dir = 16
      mut as int64: obt_dir = was3TailCallRefChain(5, 1, 0)
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Cadeia de Hashing CPS Continuo em O(1) Pilha (hash)
      mut as int64: obt_alg = was3TailCallRefChain(64, 12345, 1)
      mut as int64: esp_alg = 613556857
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (CPS Hash Chain) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
