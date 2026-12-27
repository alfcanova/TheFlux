#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x05: struct.set
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Atualizacao In-Place de Distancias Dijkstra em Structs (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB05StructSet) {
      print("=== Opcode 0xFB 0x05: struct.set ===")

      #L [1] Conferencia direta do opcode struct.set
      mut as int64: n = was3GcStructNewNode(5, 10)
      mut as int64: _sv = was3GcStructSet(n, 1, 250)
      mut as int64: obt_dir = was3GcStructGet(n, 1)
      mut as int64: esp_dir = 250
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Atualizacao In-Place de Distancias Dijkstra em Structs (path)
      mut as int64: d0 = was3GcStructNewNode(0, 0)
      mut as int64: d1 = was3GcStructNewNode(1, 1000)
      mut as int64: d2 = was3GcStructNewNode(2, 1000)
      mut as int64: cand1 = was3GcStructGet(d0, 1) + 14
      route { cand1 < was3GcStructGet(d1, 1) ==> { mut as int64: _u1 = was3GcStructSet(d1, 1, cand1) } _ ==> {} }
      mut as int64: cand2 = was3GcStructGet(d1, 1) + 9
      route { cand2 < was3GcStructGet(d2, 1) ==> { mut as int64: _u2 = was3GcStructSet(d2, 1, cand2) } _ ==> {} }
      mut as int64: obt_alg = was3GcStructGet(d1, 1) + was3GcStructGet(d2, 1)
      mut as int64: esp_alg = 37
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Dijkstra In-Place Relax) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
