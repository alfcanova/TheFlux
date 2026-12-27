#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x53: i64.lt_s
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i64*] -> [i32]
#L Algoritmo Complementar: Dijkstra Relaxation Check
#L ==============================================================================

use Was1Intrinsics

function (shouldRelaxEdge64) (as int64: new_d, as int64: old_d) as int64 {
      emit(nice, was1I64LtS(new_d, old_d), "ok")
}

program (Op0x53I64LtS) {
      print("=== Opcode 0x53: i64.lt_s (i64 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I64LtS(-5000000000, 10)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = shouldRelaxEdge64(420, 500)
      print("Algoritmo (Dijkstra Relaxation Check) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
