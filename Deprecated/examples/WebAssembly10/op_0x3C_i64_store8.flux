#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x3C: i64.store8
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Sieve Bit-Byte Marking
#L ==============================================================================

use Was1Intrinsics

function (sieveMark8) () as int64 {
      was1MemStore8(16, 1)
      was1MemStore8(17, 1)
      was1MemStore8(18, 0)
      emit(nice, was1MemLoad8U(16) + was1MemLoad8U(17) + was1MemLoad8U(18), "ok")
}

program (Op0x3CI64Store8) {
      print("=== Opcode 0x3C: i64.store8 (Linear Memory) ===")
      mut as int64: esp_dir = 199
      mut as int64: obt_dir = was1MemStore8(0, 99) * 100 + was1MemLoad8U(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 2
      mut as int64: obt_alg = sieveMark8()
      print("Algoritmo (Sieve Bit-Byte Marking) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
