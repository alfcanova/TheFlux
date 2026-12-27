#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x7D: i64.sub
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Interval Range Query 64-bit
#L ==============================================================================

use Was1Intrinsics

function (rangeQuery64) (as int64: pref_hi, as int64: pref_lo) as int64 {
      emit(nice, was1I64Sub(pref_hi, pref_lo), "ok")
}

program (Op0x7DI64Sub) {
      print("=== Opcode 0x7D: i64.sub (Integer ALU) ===")
      mut as int64: esp_dir = 7500000000
      mut as int64: obt_dir = was1I64Sub(9000000000, 1500000000)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 5500000000
      mut as int64: obt_alg = rangeQuery64(8000000000, 2500000000)
      print("Algoritmo (Interval Range Query 64-bit) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
