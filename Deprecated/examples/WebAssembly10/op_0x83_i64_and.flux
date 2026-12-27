#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x83: i64.and
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Fenwick Tree LSB Step
#L ==============================================================================

use Was1Intrinsics

function (fenwickLsb64) (as int64: idx) as int64 {
      emit(nice, was1I64Sub(idx, was1I64And(idx, 0 - idx)), "ok")
}

program (Op0x83I64And) {
      print("=== Opcode 0x83: i64.and (Integer ALU) ===")
      mut as int64: esp_dir = 4095
      mut as int64: obt_dir = was1I64And(65535, 4095)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 8
      mut as int64: obt_alg = fenwickLsb64(12)
      print("Algoritmo (Fenwick Tree LSB Step) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
