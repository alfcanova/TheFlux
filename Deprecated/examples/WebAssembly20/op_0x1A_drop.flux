#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x1A: drop
#L Secao W3C 1.0: 2.4.2 / 5.4.2 | Assinatura: [t] -> []
#L Algoritmo Complementar: RPN Stack Evaluator Discard
#L ==============================================================================

use Was1Intrinsics

function (rpnPopKeepPrimary) (as int64: keep_v, as int64: noise_v) as int64 {
      emit(nice, was1DropSecond(keep_v, noise_v), "ok")
}

program (Op0x1ADrop) {
      print("=== Opcode 0x1A: drop (Stack Drop) ===")
      mut as int64: esp_dir = 123
      mut as int64: obt_dir = was1DropSecond(123, 999)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 75
      mut as int64: obt_alg = rpnPopKeepPrimary(75, 42 * 8)
      print("Algoritmo (RPN Stack Discard) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
