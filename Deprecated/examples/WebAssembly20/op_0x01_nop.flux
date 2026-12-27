#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x01: nop
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: [] -> []
#L Algoritmo Complementar: Polynomial Checksum com Alinhamento
#L ==============================================================================

use Was1Intrinsics

function (pacedChecksum) (as list of data: xs) as int64 {
      mut as int64: h = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite {
            route {
                  i > n ==> { break }
                  _ ==> {
                        h = was1NopPassthrough(h * 31 + (xs[i] as int64))
                        i = i + 1
                  }
            }
      }
      emit(nice, h, "ok")
}

program (Op0x01Nop) {
      print("=== Opcode 0x01: nop (No-Operation) ===")
      mut as int64: esp_dir = 42
      mut as int64: obt_dir = was1NopPassthrough(42)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as list of data: seq = [4, 7, 11]
      mut as int64: esp_alg = 4072
      mut as int64: obt_alg = pacedChecksum(seq)
      print("Algoritmo (Polynomial Checksum) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
