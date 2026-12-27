#L ==============================================================================
#L WebAssembly 3.0 Opcode 0x1F: try_table
#L Categoria: Exception Handling W3C 3.0 | Algoritmo: Explorador Transacional Multi-Tag com Rollback (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0x1FTryTable) {
      print("=== Opcode 0x1F: try_table ===")

      #L [1] Conferencia direta do opcode try_table
      mut as int64: esp_dir = 641
      mut as int64: obt_dir = was3ExnTryTableMode(0, 10) + was3ExnTryTableMode(1, 10) + was3ExnTryTableMode(2, 10) + was3ExnTryTableMode(3, 10)
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Explorador Transacional Multi-Tag com Rollback (path)
      mut as list of data: modes = [0, 1, 2, 3]
      mut as list of data: costs = [20, 15, 30, 8]
      mut as int64: obt_alg = 0
      mut as int64: k = 1
      infinite {
            route {
                  k > 4 ==> { break }
                  _ ==> {
                        obt_alg = obt_alg + was3ExnTryTableMode(modes[k] as int64, costs[k] as int64)
                        k = k + 1
                  }
            }
      }
      mut as int64: esp_alg = 674
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Transactional TryTable) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
