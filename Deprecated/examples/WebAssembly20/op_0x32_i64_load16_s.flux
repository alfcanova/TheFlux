#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x32: i64.load16_s
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Edge Weight Relaxation
#L ==============================================================================

use Was1Intrinsics

function (graphDelta16S) () as int64 {
      was1MemStore16(16, 50)
      was1MemStore16(18, 65516)
      emit(nice, was1MemLoad16S(16) + was1MemLoad16S(18), "ok")
}

program (Op0x32I64Load16S) {
      print("=== Opcode 0x32: i64.load16_s (Linear Memory) ===")
      was1MemStore16(0, 65436)
      mut as int64: esp_dir = -100
      mut as int64: obt_dir = was1MemLoad16S(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 30
      mut as int64: obt_alg = graphDelta16S()
      print("Algoritmo (Edge Weight Relaxation) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
