#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x99: f64.abs
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Manhattan A* Heuristic f64
#L ==============================================================================

use Was1Intrinsics

function (manhattanF64) (as float64: dx, as float64: dy) as float64 { emit(nice, was1F64Add(was1F64Abs(dx), was1F64Abs(dy)), "ok") }

program (Op0x99F64Abs) {
      print("=== Opcode 0x99: f64.abs (IEEE-754 Float) ===")
      mut as float64: esp_dir = 9.25
      mut as float64: obt_dir = was1F64Abs(-9.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 7.75
      mut as float64: obt_alg = manhattanF64(-3.5, 4.25)
      print("Algoritmo (Manhattan A* Heuristic f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
