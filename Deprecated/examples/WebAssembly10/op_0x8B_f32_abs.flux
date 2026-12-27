#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x8B: f32.abs
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Manhattan Heuristic f32
#L ==============================================================================

use Was1Intrinsics

function (manhattanF32) (as float64: x1, as float64: y1, as float64: x2, as float64: y2) as float64 {
      emit(nice, was1F32Add(was1F32Abs(was1F32Sub(x1, x2)), was1F32Abs(was1F32Sub(y1, y2))), "ok")
}

program (Op0x8BF32Abs) {
      print("=== Opcode 0x8B: f32.abs (IEEE-754 Float) ===")
      mut as float64: esp_dir = 7.5
      mut as float64: obt_dir = was1F32Abs(-7.5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 6.5
      mut as float64: obt_alg = manhattanF32(1.5, -2.5, 4.0, 1.5)
      print("Algoritmo (Manhattan Heuristic f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
