#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x58: i64.le_u
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i64*] -> [i32]
#L Algoritmo Complementar: Unsigned Memory Slice Limit
#L ==============================================================================

use Was1Intrinsics

function (withinU64Limit) (as int64: off, as int64: cap) as int64 {
      emit(nice, was1I64LeU(off, cap), "ok")
}

program (Op0x58I64LeU) {
      print("=== Opcode 0x58: i64.le_u (i64 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I64LeU(123, -1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = withinU64Limit(4096, -1)
      print("Algoritmo (Unsigned Memory Slice Limit) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
