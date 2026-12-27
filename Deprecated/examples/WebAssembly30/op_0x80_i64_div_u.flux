#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x80: i64.div_u
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Unsigned Big-Int Chunking
#L ==============================================================================

use Was1Intrinsics

function (chunksU64) (as int64: x) as int64 {
      emit(nice, was1I64DivU(x, 1000000000), "ok")
}

program (Op0x80I64DivU) {
      print("=== Opcode 0x80: i64.div_u (Integer ALU) ===")
      mut as int64: esp_dir = 1844674407370955151
      mut as int64: obt_dir = was1I64DivU((-100), 10)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 18446744073
      mut as int64: obt_alg = chunksU64((-1))
      print("Algoritmo (Unsigned Big-Int Chunking) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
