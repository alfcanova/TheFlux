#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x31: i64.load8_u
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: ASCII Hash Accumulator
#L ==============================================================================

use Was1Intrinsics

function (asciiHash64) () as int64 {
      was1MemStore8(16, 65)
      was1MemStore8(17, 66)
      emit(nice, was1MemLoad8U(16) * 31 + was1MemLoad8U(17), "ok")
}

program (Op0x31I64Load8U) {
      print("=== Opcode 0x31: i64.load8_u (Linear Memory) ===")
      was1MemStore8(0, 246)
      mut as int64: esp_dir = 246
      mut as int64: obt_dir = was1MemLoad8U(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 2081
      mut as int64: obt_alg = asciiHash64()
      print("Algoritmo (ASCII Hash Accumulator) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
