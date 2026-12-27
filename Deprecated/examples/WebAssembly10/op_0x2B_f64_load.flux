#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x2B: f64.load
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: 2D Edge Weight Load
#L ==============================================================================

use Was1Intrinsics

function (pathWeightSumF64) () as float64 {
      was1MemStoreF64(24, 4.5)
      was1MemStoreF64(32, 3.25)
      emit(nice, was1MemLoadF64(24) + was1MemLoadF64(32), "ok")
}

program (Op0x2BF64Load) {
      print("=== Opcode 0x2B: f64.load (Linear Memory) ===")
      was1MemStoreF64(0, 12.25)
      mut as float64: esp_dir = 12.25
      mut as float64: obt_dir = was1MemLoadF64(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 7.75
      mut as float64: obt_alg = pathWeightSumF64()
      print("Algoritmo (2D Edge Weight Load) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
