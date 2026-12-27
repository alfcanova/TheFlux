#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x1E: i31.get_u
#L Categoria: Wasm GC Unboxed Ints W3C 3.0 | Algoritmo: Hash Modular 31-bit Unsigned em IDs Empacotados (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB1EI31GetU) {
      print("=== Opcode 0xFB 0x1E: i31.get_u ===")

      #L [1] Conferencia direta do opcode i31.get_u
      mut as int64: r = was3GcRefI31(-1)
      mut as int64: obt_dir = was3GcI31GetU(r)
      mut as int64: esp_dir = 2147483647
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Hash Modular 31-bit Unsigned em IDs Empacotados (hash)
      mut as int64: r1 = was3GcRefI31(1000000000)
      mut as int64: r2 = was3GcRefI31(2147483640)
      mut as int64: r3 = was3GcRefI31(-1)
      mut as int64: acc = was3GcI31GetU(r1) % 65521
      acc = (acc * 31 + (was3GcI31GetU(r2) % 65521)) % 65521
      acc = (acc * 31 + (was3GcI31GetU(r3) % 65521)) % 65521
      mut as int64: obt_alg = acc
      mut as int64: esp_alg = 23738
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Unsigned 31-bit Modular Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
