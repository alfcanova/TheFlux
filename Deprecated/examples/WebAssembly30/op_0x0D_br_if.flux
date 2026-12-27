#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x0D: br_if
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: [t* i32] -> [t*]
#L Algoritmo Complementar: Filtered Partition / ReLU
#L ==============================================================================

use Was1Intrinsics

function (reluArraySum) (as list of data: xs) as int64 {
      mut as int64: total = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite {
            route {
                  i > n ==> { break }
                  _ ==> {
                        total = total + was1BrIfClampZero(xs[i] as int64)
                        i = i + 1
                  }
            }
      }
      emit(nice, total, "ok")
}

program (Op0x0DBrIf) {
      print("=== Opcode 0x0D: br_if (Conditional Branch) ===")
      mut as int64: esp_dir = 0
      mut as int64: obt_dir = was1BrIfClampZero(-9)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as list of data: arr = [-5, 10, -2, 25, 0, 8]
      mut as int64: esp_alg = 43
      mut as int64: obt_alg = reluArraySum(arr)
      print("Algoritmo (ReLU Filtered Partition Sum) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
