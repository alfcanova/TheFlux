#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x18: br_on_cast
#L Categoria: Wasm GC Control Flow W3C 3.0 | Algoritmo: Pattern-Matching Sem Desperdicio em Avaliador AST (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB18BrOnCast) {
      print("=== Opcode 0xFB 0x18: br_on_cast ===")

      #L [1] Conferencia direta do opcode br_on_cast
      mut as int64: p = was3GcStructNewPath(1, 88, 1, 2)
      mut as int64: n = was3GcStructNewNode(1, 10)
      mut as int64: obt_dir = was3GcBrOnCastPath(p, -1) + was3GcBrOnCastPath(n, -5)
      mut as int64: esp_dir = 83
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Pattern-Matching Sem Desperdicio em Avaliador AST (search)
      mut as int64: p1 = was3GcStructNewPath(1, 42, 0, 0)
      mut as int64: p2 = was3GcStructNewPath(1, 58, 0, 0)
      mut as int64: n1 = was3GcStructNewNode(2, 999)
      mut as list of data: items = [n1, p1, 0, p2]
      mut as int64: sum = 0
      mut as int64: k = 1
      infinite {
            route {
                  k > 4 ==> { break }
                  _ ==> { sum = sum + was3GcBrOnCastPath(items[k] as int64, 0); k = k + 1 }
            }
      }
      mut as int64: obt_alg = sum
      mut as int64: esp_alg = 100
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Zero-Cost Pattern Match) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
