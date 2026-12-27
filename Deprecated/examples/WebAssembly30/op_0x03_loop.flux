#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x03: loop
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: [blocktype] instr* end
#L Algoritmo Complementar: Triangular Counting Loop
#L ==============================================================================

use Was1Intrinsics

function (triangularSearchSum) (as int64: k) as int64 {
      emit(nice, was1LoopSumN(k), "ok")
}

program (Op0x03Loop) {
      print("=== Opcode 0x03: loop (Structured Loop) ===")
      mut as int64: esp_dir = 55
      mut as int64: obt_dir = was1LoopSumN(10)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 210
      mut as int64: obt_alg = triangularSearchSum(20)
      print("Algoritmo (Triangular Number / Loop Counting) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
