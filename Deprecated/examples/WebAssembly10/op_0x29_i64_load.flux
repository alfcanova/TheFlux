#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x29: i64.load
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Prefix Sum Query
#L ==============================================================================

use Was1Intrinsics

function (prefixSumMem64) () as int64 {
      was1MemStore64(32, 100)
      was1MemStore64(40, was1MemLoad64(32) + 250)
      was1MemStore64(48, was1MemLoad64(40) + 150)
      emit(nice, was1MemLoad64(48), "ok")
}

program (Op0x29I64Load) {
      print("=== Opcode 0x29: i64.load (Linear Memory) ===")
      was1MemStore64(0, 9876543210)
      mut as int64: esp_dir = 9876543210
      mut as int64: obt_dir = was1MemLoad64(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 500
      mut as int64: obt_alg = prefixSumMem64()
      print("Algoritmo (Prefix Sum Query) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
