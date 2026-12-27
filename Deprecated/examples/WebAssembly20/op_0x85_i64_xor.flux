#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x85: i64.xor
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Xorshift64 PRNG Step
#L ==============================================================================

use Was1Intrinsics

function (xorshift64Step) (as int64: s) as int64 {
      mut as int64: x = was1I64Xor(s, was1I64Shl(s, 13))
      x = was1I64Xor(x, was1I64ShrU(x, 7))
      emit(nice, was1I64Xor(x, was1I64Shl(x, 17)), "ok")
}

program (Op0x85I64Xor) {
      print("=== Opcode 0x85: i64.xor (Integer ALU) ===")
      mut as int64: esp_dir = 1070693738974
      mut as int64: obt_dir = was1I64Xor(123456789012, 987654321098)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1082269761
      mut as int64: obt_alg = xorshift64Step(1)
      print("Algoritmo (Xorshift64 PRNG Step) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
