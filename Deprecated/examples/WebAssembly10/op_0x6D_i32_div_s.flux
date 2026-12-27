#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x6D: i32.div_s
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Binary Search Midpoint Step
#L ==============================================================================

use Was1Intrinsics

function (midStepS32) (as int64: lo, as int64: hi) as int64 {
      emit(nice, was1I32Add(lo, was1I32DivS(was1I32Sub(hi, lo), 2)), "ok")
}

program (Op0x6DI32DivS) {
      print("=== Opcode 0x6D: i32.div_s (Integer ALU) ===")
      mut as int64: esp_dir = -7
      mut as int64: obt_dir = was1I32DivS(-45, 6)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 27
      mut as int64: obt_alg = midStepS32(10, 44)
      print("Algoritmo (Binary Search Midpoint Step) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
