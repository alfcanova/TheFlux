#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x9A: f64.neg
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Gradient Descent Step f64
#L ==============================================================================

use Was1Intrinsics

function (gradStepF64) (as float64: g) as float64 { emit(nice, was1F64Mul(0.25, was1F64Neg(g)), "ok") }

program (Op0x9AF64Neg) {
      print("=== Opcode 0x9A: f64.neg (IEEE-754 Float) ===")
      mut as float64: esp_dir = -5.75
      mut as float64: obt_dir = was1F64Neg(5.75)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = -2.5
      mut as float64: obt_alg = gradStepF64(10.0)
      print("Algoritmo (Gradient Descent Step f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
