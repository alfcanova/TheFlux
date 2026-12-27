#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x84: i64.or
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: 64-bit Bitset Union
#L ==============================================================================

use Was1Intrinsics

function (bitsetUnion64) (as int64: a, as int64: b) as int64 {
      emit(nice, was1I64Popcnt(was1I64Or(a, b)), "ok")
}

program (Op0x84I64Or) {
      print("=== Opcode 0x84: i64.or (Integer ALU) ===")
      mut as int64: esp_dir = 1099511628031
      mut as int64: obt_dir = was1I64Or(1 << 40, 255)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 2
      mut as int64: obt_alg = bitsetUnion64(1 << 40, (1 << 50) | (1 << 40))
      print("Algoritmo (64-bit Bitset Union) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
