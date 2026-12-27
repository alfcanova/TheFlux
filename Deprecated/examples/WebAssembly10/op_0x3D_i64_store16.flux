#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x3D: i64.store16
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Sparse Adj List Store
#L ==============================================================================

use Was1Intrinsics

function (adjStore16) () as int64 {
      was1MemStore16(16, 3)
      was1MemStore16(18, 900)
      emit(nice, was1MemLoad16U(16) * was1MemLoad16U(18), "ok")
}

program (Op0x3DI64Store16) {
      print("=== Opcode 0x3D: i64.store16 (Linear Memory) ===")
      mut as int64: esp_dir = 232100
      mut as int64: obt_dir = was1MemStore16(0, 32100) * 100000 + was1MemLoad16U(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 2700
      mut as int64: obt_alg = adjStore16()
      print("Algoritmo (Sparse Adj List Store) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
