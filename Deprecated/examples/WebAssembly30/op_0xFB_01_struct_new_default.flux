#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x01: struct.new_default
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Pool Pre-alocado de Nos BFS Padrao (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB01StructNewDefault) {
      print("=== Opcode 0xFB 0x01: struct.new_default ===")

      #L [1] Conferencia direta do opcode struct.new_default
      mut as int64: d = was3GcStructNewDefault(2)
      mut as int64: obt_dir = was3GcStructGet(d, 0) + was3GcStructGet(d, 1) + was3GcStructGet(d, 2) + was3GcStructGet(d, 3)
      mut as int64: esp_dir = 0
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Pool Pre-alocado de Nos BFS Padrao (path)
      mut as int64: q1 = was3GcStructNewDefault(0)
      mut as int64: q2 = was3GcStructNewDefault(0)
      mut as int64: q3 = was3GcStructNewDefault(0)
      mut as int64: _a = was3GcStructSet(q1, 1, 10)
      mut as int64: _b = was3GcStructSet(q2, 1, 25)
      mut as int64: _c = was3GcStructSet(q3, 1, 40)
      mut as int64: obt_alg = was3GcStructGet(q1, 1) + was3GcStructGet(q2, 1) + was3GcStructGet(q3, 1)
      mut as int64: esp_alg = 75
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (BFS Pool Default) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
