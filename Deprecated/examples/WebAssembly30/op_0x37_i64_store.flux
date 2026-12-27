#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x37: i64.store
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: FIFO Queue Ring Store
#L ==============================================================================

use Was1Intrinsics

function (fifoQueue64) () as int64 {
      was1MemStore64(32, 11)
      was1MemStore64(40, 22)
      emit(nice, was1MemLoad64(32) + was1MemLoad64(40), "ok")
}

program (Op0x37I64Store) {
      print("=== Opcode 0x37: i64.store (Linear Memory) ===")
      mut as int64: esp_dir = 877777
      mut as int64: obt_dir = was1MemStore64(0, 77777) * 100000 + was1MemLoad64(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 33
      mut as int64: obt_alg = fifoQueue64()
      print("Algoritmo (FIFO Queue Ring Store) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
