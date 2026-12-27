#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x33: i64.load16_u
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Fenwick Index Probe
#L ==============================================================================

use Was1Intrinsics

function (fenwickPairSum) () as int64 {
      was1MemStore16(16, 30000)
      was1MemStore16(18, 35000)
      emit(nice, was1MemLoad16U(16) + was1MemLoad16U(18), "ok")
}

program (Op0x33I64Load16U) {
      print("=== Opcode 0x33: i64.load16_u (Linear Memory) ===")
      was1MemStore16(0, 60000)
      mut as int64: esp_dir = 60000
      mut as int64: obt_dir = was1MemLoad16U(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 65000
      mut as int64: obt_alg = fenwickPairSum()
      print("Algoritmo (Fenwick Index Probe) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
