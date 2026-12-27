#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x2A: f32.load
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Moving Average f32
#L ==============================================================================

use Was1Intrinsics

function (movingAvgF32Mem) () as float64 {
      was1MemStoreF32(16, 1.5)
      was1MemStoreF32(20, 2.5)
      emit(nice, (was1MemLoadF32(16) + was1MemLoadF32(20)) * 0.5, "ok")
}

program (Op0x2AF32Load) {
      print("=== Opcode 0x2A: f32.load (Linear Memory) ===")
      was1MemStoreF32(0, 3.75)
      mut as float64: esp_dir = 3.75
      mut as float64: obt_dir = was1MemLoadF32(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 2.0
      mut as float64: obt_alg = movingAvgF32Mem()
      print("Algoritmo (Moving Average f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
