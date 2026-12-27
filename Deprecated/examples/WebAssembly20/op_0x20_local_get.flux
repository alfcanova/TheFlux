#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x20: local.get
#L Secao W3C 1.0: 2.4.3 / 5.4.3 | Assinatura: [] -> [t]
#L Algoritmo Complementar: Register Fibonacci Sequence
#L ==============================================================================

use Was1Intrinsics

function (fibLocalsRead) (as int64: n) as int64 {
      mut as int64: p = 0
      mut as int64: c = 1
      mut as int64: k = 1
      infinite {
            route {
                  k > n ==> { break }
                  _ ==> {
                        mut as int64: packed = was1LocalSwapMix(p, c)
                        mut as int64: nx = p + c
                        p = c
                        c = nx
                        k = k + 1
                  }
            }
      }
      emit(nice, c, "ok")
}

program (Op0x20LocalGet) {
      print("=== Opcode 0x20: local.get (Local Get) ===")
      mut as int64: esp_dir = 20001
      mut as int64: obt_dir = was1LocalSwapMix(1, 20)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 89
      mut as int64: obt_alg = fibLocalsRead(10)
      print("Algoritmo (Register-Only Fibonacci) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
