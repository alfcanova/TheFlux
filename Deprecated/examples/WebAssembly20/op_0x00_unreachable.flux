#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x00: unreachable
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: [] -> [] (guarded)
#L Algoritmo Complementar: Sort Invariant Verification
#L ==============================================================================

use Was1Intrinsics

function (checkSortedWithTrapGuard) (as list of data: xs) as int64 {
      mut as int64: n = stdCollectionLength(xs)
      mut as int64: ok = 1
      mut as int64: i = 1
      infinite {
            route {
                  i >= n ==> { break }
                  _ ==> {
                        route { (xs[i] as int64) > (xs[i + 1] as int64) ==> { ok = 0 } _ ==> {} }
                        i = i + 1
                  }
            }
      }
      emit(nice, was1UnreachableGuard(ok), "ok")
}

program (Op0x00Unreachable) {
      print("=== Opcode 0x00: unreachable (Trap Guard) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1UnreachableGuard(1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as list of data: sorted = [3, 7, 12, 19, 25]
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = checkSortedWithTrapGuard(sorted)
      print("Algoritmo (Sort Invariant Guard) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
