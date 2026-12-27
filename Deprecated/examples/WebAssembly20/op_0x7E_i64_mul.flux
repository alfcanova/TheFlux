#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x7E: i64.mul
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: SplitMix64 Step Hash
#L ==============================================================================

use Was1Intrinsics

function (hashMul64) (as int64: x) as int64 {
      emit(nice, was1I64Mul(was1I64Xor(x, 12345), 2685821657736338717), "ok")
}

program (Op0x7EI64Mul) {
      print("=== Opcode 0x7E: i64.mul (Integer ALU) ===")
      mut as int64: esp_dir = 10000000000
      mut as int64: obt_dir = was1I64Mul(100000, 100000)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 8057464973209016151
      mut as int64: obt_alg = hashMul64(12346)
      print("Algoritmo (SplitMix64 Step Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
