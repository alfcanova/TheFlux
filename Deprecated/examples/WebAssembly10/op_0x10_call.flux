#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x10: call
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: [t1*] -> [t2*]
#L Algoritmo Complementar: Composed Path Step Calls
#L ==============================================================================

use Was1Intrinsics

function (edgeCostStep) (as int64: a, as int64: b) as int64 {
      emit(nice, a * 2 + b, "ok")
}
function (pathCostChain) (as int64: x, as int64: y, as int64: z) as int64 {
      mut as int64: s1 = edgeCostStep(x, y)
      emit(nice, edgeCostStep(s1, z), "ok")
}

program (Op0x10Call) {
      print("=== Opcode 0x10: call (Direct Call) ===")
      mut as int64: esp_dir = 17
      mut as int64: obt_dir = edgeCostStep(5, 7)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 43
      mut as int64: obt_alg = pathCostChain(5, 7, 9)
      print("Algoritmo (Recursive Path Composition) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
