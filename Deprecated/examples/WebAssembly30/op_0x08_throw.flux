#L ==============================================================================
#L WebAssembly 3.0 Opcode 0x08: throw
#L Categoria: Exception Handling W3C 3.0 | Algoritmo: Busca DFS com Corte Precoce via throw (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0x08Throw) {
      print("=== Opcode 0x08: throw ===")

      #L [1] Conferencia direta do opcode throw
      mut as int64: esp_dir = 30042
      mut as int64: obt_dir = was3ExnThrowCustom(3, 42)
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Busca DFS com Corte Precoce via throw (search)
      mut as list of data: tree = [12, 27, 45, 99, 64, 81]
      mut as int64: alvo = 99
      mut as int64: obt_alg = -1
      mut as int64: i = 1
      infinite {
            route {
                  i > 6 ==> { break }
                  (tree[i] as int64) == alvo ==> {
                        obt_alg = was3ExnThrowCustom(i, alvo)
                        break
                  }
                  _ ==> { i = i + 1 }
            }
      }
      mut as int64: esp_alg = 40099
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (DFS Cutoff Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
