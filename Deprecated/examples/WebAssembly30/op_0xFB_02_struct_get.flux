#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x02: struct.get
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Soma de Chaves por Faixa em Cadeia BST GC (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB02StructGet) {
      print("=== Opcode 0xFB 0x02: struct.get ===")

      #L [1] Conferencia direta do opcode struct.get
      mut as int64: h = was3GcStructNewHash(4, 33, 9876, 0)
      mut as int64: obt_dir = was3GcStructGet(h, 0) + was3GcStructGet(h, 1) + was3GcStructGet(h, 2)
      mut as int64: esp_dir = 9913
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Soma de Chaves por Faixa em Cadeia BST GC (search)
      mut as int64: e4 = was3GcStructNewHash(4, 1, 55, 0)
      mut as int64: e3 = was3GcStructNewHash(3, 1, 45, e4)
      mut as int64: e2 = was3GcStructNewHash(2, 1, 25, e3)
      mut as int64: e1 = was3GcStructNewHash(1, 1, 15, e2)
      mut as int64: cur = e1
      mut as int64: sum = 0
      infinite {
            route {
                  cur == 0 ==> { break }
                  _ ==> {
                        mut as int64: kv = was3GcStructGet(cur, 2)
                        route { kv >= 25 and kv <= 45 ==> { sum = sum + kv } _ ==> {} }
                        cur = was3GcStructGet(cur, 3)
                  }
            }
      }
      mut as int64: obt_alg = sum
      mut as int64: esp_alg = 70
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (BST Range Sum Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
