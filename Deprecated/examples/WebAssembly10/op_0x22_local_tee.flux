#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x22: local.tee
#L Secao W3C 1.0: 2.4.3 / 5.4.3 | Assinatura: [t] -> [t]
#L Algoritmo Complementar: Horner Polynomial / Tee Step
#L ==============================================================================

use Was1Intrinsics

function (rollingHashTee) (as list of data: xs) as int64 {
      mut as int64: acc = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite {
            route {
                  i > n ==> { break }
                  _ ==> { acc = acc + was1LocalTeeSquarePlusOne(xs[i] as int64); i = i + 1 }
            }
      }
      emit(nice, acc, "ok")
}

program (Op0x22LocalTee) {
      print("=== Opcode 0x22: local.tee (Local Tee) ===")
      mut as int64: esp_dir = 49
      mut as int64: obt_dir = was1LocalTeeSquarePlusOne(6)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as list of data: seq = [1, 2, 3]
      mut as int64: esp_alg = 29
      mut as int64: obt_alg = rollingHashTee(seq)
      print("Algoritmo (Horner Square-Step Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
