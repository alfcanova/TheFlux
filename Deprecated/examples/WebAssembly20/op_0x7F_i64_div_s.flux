#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x7F: i64.div_s
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Weighted Centroid 64-bit
#L ==============================================================================

use Was1Intrinsics

function (avgSigned64) (as int64: a, as int64: b) as int64 {
      emit(nice, was1I64DivS(was1I64Add(a, b), 2), "ok")
}

program (Op0x7FI64DivS) {
      print("=== Opcode 0x7F: i64.div_s (Integer ALU) ===")
      mut as int64: esp_dir = -2500000000
      mut as int64: obt_dir = was1I64DivS(-10000000000, 4)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 4000000000
      mut as int64: obt_alg = avgSigned64(6000000000, 2000000000)
      print("Algoritmo (Weighted Centroid 64-bit) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
