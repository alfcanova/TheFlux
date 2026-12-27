#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x54: i64.lt_u
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i64*] -> [i32]
#L Algoritmo Complementar: Unsigned Hash Order
#L ==============================================================================

use Was1Intrinsics

function (minU64Compare) (as int64: a, as int64: b) as int64 {
      route { was1I64LtU(a, b) == 1 ==> { emit(nice, a, "ok") } _ ==> { emit(nice, b, "ok") } }
}

program (Op0x54I64LtU) {
      print("=== Opcode 0x54: i64.lt_u (i64 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I64LtU(42, -100)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 75
      mut as int64: obt_alg = minU64Compare(75, -10)
      print("Algoritmo (Unsigned Hash Order) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
