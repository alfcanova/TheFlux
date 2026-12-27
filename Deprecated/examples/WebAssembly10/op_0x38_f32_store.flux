#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x38: f32.store
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Filter Buffer f32 Store
#L ==============================================================================

use Was1Intrinsics

function (filterWriteF32) () as float64 {
      was1MemStoreF32(16, 1.25)
      was1MemStoreF32(20, 2.5)
      emit(nice, was1MemLoadF32(16) * was1MemLoadF32(20), "ok")
}

program (Op0x38F32Store) {
      print("=== Opcode 0x38: f32.store (Linear Memory) ===")
      mut as float64: esp_dir = 402.25
      mut as float64: obt_dir = was1MemStoreF32(0, 2.25) * 100 + was1MemLoadF32(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 3.125
      mut as float64: obt_alg = filterWriteF32()
      print("Algoritmo (Filter Buffer f32 Store) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
