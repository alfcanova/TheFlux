#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x7B: i64.popcnt
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: 64-bit Bloom Popcount
#L ==============================================================================

use Was1Intrinsics

function (bloomIntersectCount64) (as int64: a, as int64: b) as int64 {
      emit(nice, was1I64Popcnt(was1I64And(a, b)), "ok")
}

program (Op0x7BI64Popcnt) {
      print("=== Opcode 0x7B: i64.popcnt (Integer ALU) ===")
      mut as int64: esp_dir = 4
      mut as int64: obt_dir = was1I64Popcnt((1 << 48) | (7 << 12))
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 7
      mut as int64: obt_alg = bloomIntersectCount64(65535, 10922)
      print("Algoritmo (64-bit Bloom Popcount) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
