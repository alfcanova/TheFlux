#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x34: i64.load32_s
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Signed Offset Search
#L ==============================================================================

use Was1Intrinsics

function (signedPathCost32) () as int64 {
      was1MemStore32(16, 1000)
      was1MemStore32(20, -250)
      emit(nice, was1MemLoad32S(16) + was1MemLoad32S(20), "ok")
}

program (Op0x34I64Load32S) {
      print("=== Opcode 0x34: i64.load32_s (Linear Memory) ===")
      was1MemStore32(0, -50000)
      mut as int64: esp_dir = -50000
      mut as int64: obt_dir = was1MemLoad32S(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 750
      mut as int64: obt_alg = signedPathCost32()
      print("Algoritmo (Signed Offset Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
