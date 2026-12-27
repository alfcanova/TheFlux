#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x21: local.set
#L Secao W3C 1.0: 2.4.3 / 5.4.3 | Assinatura: [t] -> []
#L Algoritmo Complementar: Sorted Pair Local Swap
#L ==============================================================================

use Was1Intrinsics

function (swapOrderPair) (as int64: x, as int64: y) as int64 {
      route {
            x > y ==> { emit(nice, was1LocalSwapMix(x, y), "ok") }
            _ ==> { emit(nice, was1LocalSwapMix(y, x), "ok") }
      }
}

program (Op0x21LocalSet) {
      print("=== Opcode 0x21: local.set (Local Set) ===")
      mut as int64: esp_dir = 7005
      mut as int64: obt_dir = was1LocalSwapMix(5, 7)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 3009
      mut as int64: obt_alg = swapOrderPair(9, 3)
      print("Algoritmo (Sorted Pair Local Swap) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
