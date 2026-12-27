#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x1B: select
#L Secao W3C 1.0: 2.4.2 / 5.4.2 | Assinatura: [t t i32] -> [t]
#L Algoritmo Complementar: Branchless Sorting Network
#L ==============================================================================

use Was1Intrinsics

function (sortingNetwork4) (as int64: a0, as int64: b0, as int64: c0, as int64: d0) as int64 {
      mut as int64: lo1 = was1SelectI64(a0, b0, a0 <= b0)
      mut as int64: hi1 = was1SelectI64(a0, b0, a0 > b0)
      mut as int64: lo2 = was1SelectI64(c0, d0, c0 <= d0)
      mut as int64: hi2 = was1SelectI64(c0, d0, c0 > d0)
      mut as int64: min_all = was1SelectI64(lo1, lo2, lo1 <= lo2)
      mut as int64: max_all = was1SelectI64(hi1, hi2, hi1 >= hi2)
      emit(nice, min_all * 100 + max_all, "ok")
}

program (Op0x1BSelect) {
      print("=== Opcode 0x1B: select (Branchless Select) ===")
      mut as int64: esp_dir = 777
      mut as int64: obt_dir = was1SelectI64(777, 333, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1298
      mut as int64: obt_alg = sortingNetwork4(45, 12, 98, 33)
      print("Algoritmo (Sorting Network Min-Max) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
