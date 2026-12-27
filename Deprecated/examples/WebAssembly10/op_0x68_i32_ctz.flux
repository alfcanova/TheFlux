#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x68: i32.ctz
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Lowest-Set-Bit Neighbor Iter
#L ==============================================================================

use Was1Intrinsics

function (visitMaskCtz) (as int64: mask) as int64 {
      mut as int64: sum_idx = 0
      mut as int64: m = mask
      infinite {
            route {
                  m == 0 ==> { break }
                  _ ==> {
                        sum_idx = sum_idx + was1I32Ctz(m)
                        m = m & (m - 1)
                  }
            }
      }
      emit(nice, sum_idx, "ok")
}

program (Op0x68I32Ctz) {
      print("=== Opcode 0x68: i32.ctz (Integer ALU) ===")
      mut as int64: esp_dir = 16
      mut as int64: obt_dir = was1I32Ctz(983040)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 9
      mut as int64: obt_alg = visitMaskCtz(42)
      print("Algoritmo (Lowest-Set-Bit Neighbor Iter) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
