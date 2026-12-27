#L ==============================================================================
#L WebAssembly 3.0 Opcode 0x0A: throw_ref
#L Categoria: Exception Handling W3C 3.0 | Algoritmo: Validador em Cadeia com Re-lancamento Auditado via throw_ref (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0x0AThrowRef) {
      print("=== Opcode 0x0A: throw_ref ===")

      #L [1] Conferencia direta do opcode throw_ref
      mut as int64: esp_dir = 50107
      mut as int64: obt_dir = was3ExnRethrowChain(5, 7, 100)
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Validador em Cadeia com Re-lancamento Auditado via throw_ref (hash)
      mut as list of data: pkt = [14, 37, 19]
      mut as int64: checksum = 0
      mut as int64: obt_alg = 0
      mut as int64: k = 1
      infinite {
            route {
                  k > 3 ==> { break }
                  _ ==> {
                        mut as int64: v = pkt[k] as int64
                        checksum = checksum + v
                        route {
                              v > 30 ==> {
                                    obt_alg = was3ExnRethrowChain(k, v, checksum * 10)
                                    break
                              }
                              _ ==> {}
                        }
                        k = k + 1
                  }
            }
      }
      mut as int64: esp_alg = 20547
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Audit Chain Rethrow) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
