#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x00: struct.new
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Construcao de Arvore Merkle em Structs GC (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB00StructNew) {
      print("=== Opcode 0xFB 0x00: struct.new ===")

      #L [1] Conferencia direta do opcode struct.new
      mut as int64: n = was3GcStructNewNode(7, 123)
      mut as int64: obt_dir = was3GcStructGet(n, 0) * 1000 + was3GcStructGet(n, 1)
      mut as int64: esp_dir = 7123
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Construcao de Arvore Merkle em Structs GC (hash)
      mut as int64: l1 = was3GcStructNewHash(1, 17, 111, 0)
      mut as int64: l2 = was3GcStructNewHash(2, 29, 222, 0)
      mut as int64: comb = (was3GcStructGet(l1, 2) * 31 + was3GcStructGet(l2, 2)) ^ (was3GcStructGet(l1, 1) + was3GcStructGet(l2, 1))
      mut as int64: root = was3GcStructNewHash(9, 46, comb, l1)
      mut as int64: obt_alg = was3GcStructGet(root, 2)
      mut as int64: esp_alg = 3681
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Merkle Tree Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
