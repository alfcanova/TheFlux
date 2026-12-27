#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x39: f64.store
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Distance Matrix Write
#L ==============================================================================

use Was1Intrinsics

function (matrixWriteF64) () as float64 {
      was1MemStoreF64(24, 3.5)
      was1MemStoreF64(32, 4.25)
      emit(nice, was1MemLoadF64(24) + was1MemLoadF64(32), "ok")
}

program (Op0x39F64Store) {
      print("=== Opcode 0x39: f64.store (Linear Memory) ===")
      mut as float64: esp_dir = 808.5
      mut as float64: obt_dir = was1MemStoreF64(0, 8.5) * 100 + was1MemLoadF64(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 7.75
      mut as float64: obt_alg = matrixWriteF64()
      print("Algoritmo (Distance Matrix Write) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
