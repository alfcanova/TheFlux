#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x04: if
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: [i32] -> [t]
#L Algoritmo Complementar: Binary Search Decision Split
#L ==============================================================================

use Was1Intrinsics

function (binaryStepSearch) (as int64: target, as int64: low, as int64: high) as int64 {
      mut as int64: mid = (low + high) /i 2
      emit(nice, was1IfElsePick(target >= mid, high, low), "ok")
}

program (Op0x04If) {
      print("=== Opcode 0x04: if (Conditional If) ===")
      mut as int64: esp_dir = 100
      mut as int64: obt_dir = was1IfElsePick(1, 100, 200)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 64
      mut as int64: obt_alg = binaryStepSearch(40, 0, 64)
      print("Algoritmo (Binary Decision Split) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
