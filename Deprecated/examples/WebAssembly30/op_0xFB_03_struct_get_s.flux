#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x03: struct.get_s
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Relaxamento Bellman-Ford com Arestas Negativas Empacotadas (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB03StructGetS) {
      print("=== Opcode 0xFB 0x03: struct.get_s ===")

      #L [1] Conferencia direta do opcode struct.get_s
      mut as int64: p = was3GcStructNewPath(1, 10, -17, -420)
      mut as int64: obt_dir = was3GcStructGetS(p, 2) + was3GcStructGetS(p, 3)
      mut as int64: esp_dir = -437
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Relaxamento Bellman-Ford com Arestas Negativas Empacotadas (path)
      mut as int64: p1 = was3GcStructNewPath(1, 10, -12, -200)
      mut as int64: p2 = was3GcStructNewPath(2, 20, 8, -35)
      mut as int64: p3 = was3GcStructNewPath(3, 30, -5, 14)
      mut as int64: dist = 100
      dist = dist + was3GcStructGetS(p1, 2) + was3GcStructGetS(p2, 2) + was3GcStructGetS(p3, 2)
      dist = dist + was3GcStructGetS(p1, 3) + was3GcStructGetS(p2, 3) + was3GcStructGetS(p3, 3)
      mut as int64: obt_alg = dist
      mut as int64: esp_alg = -130
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Bellman-Ford Negative) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
