#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x04: struct.get_u
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Histograma em Trie Compacta 8/16-bit Sem Sinal (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB04StructGetU) {
      print("=== Opcode 0xFB 0x04: struct.get_u ===")

      #L [1] Conferencia direta do opcode struct.get_u
      mut as int64: p = was3GcStructNewPath(1, 0, -1, -2)
      mut as int64: obt_dir = was3GcStructGetU(p, 2) + was3GcStructGetU(p, 3)
      mut as int64: esp_dir = 65789
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Histograma em Trie Compacta 8/16-bit Sem Sinal (hash)
      mut as int64: t1 = was3GcStructNewPath(1, 0, 200, 40000)
      mut as int64: t2 = was3GcStructNewPath(2, 0, 240, 50000)
      mut as int64: obt_alg = was3GcStructGetU(t1, 2) + was3GcStructGetU(t2, 2) + was3GcStructGetU(t1, 3) + was3GcStructGetU(t2, 3)
      mut as int64: esp_alg = 90440
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Unsigned Compact Trie) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
