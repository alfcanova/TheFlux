#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x51: i64.eq
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i64*] -> [i32]
#L Algoritmo Complementar: 64-bit Hash Key Match
#L ==============================================================================

use Was1Intrinsics

function (lookupHash64) (as list of data: keys, as int64: k) as int64 {
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(keys)
      infinite { route { i > n ==> { emit(nice, 0, "ok") } was1I64Eq(keys[i] as int64, k) == 1 ==> { emit(nice, i, "ok") } _ ==> { i = i + 1 } } }
}

program (Op0x51I64Eq) {
      print("=== Opcode 0x51: i64.eq (i64 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I64Eq(9876543210, 9876543210)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 2
      mut as int64: obt_alg = lookupHash64([111111111111, 222222222222, 333333333333], 222222222222)
      print("Algoritmo (64-bit Hash Key Match) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
