#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x05: else
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: if ... else ... end
#L Algoritmo Complementar: Min-Heap Child Router
#L ==============================================================================

use Was1Intrinsics

function (heapPickChild) (as int64: left_v, as int64: right_v) as int64 {
      emit(nice, was1IfElsePick(left_v <= right_v, left_v, right_v), "ok")
}

program (Op0x05Else) {
      print("=== Opcode 0x05: else (Else Branch) ===")
      mut as int64: esp_dir = 200
      mut as int64: obt_dir = was1IfElsePick(0, 100, 200)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 14
      mut as int64: obt_alg = heapPickChild(29, 14)
      print("Algoritmo (Min-Heap Child Selection) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
