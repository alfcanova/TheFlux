#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xA1: f64.sub
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Convergence Residual f64
#L ==============================================================================

use Was1Intrinsics

function (residualF64) (as float64: x, as float64: target) as float64 { emit(nice, was1F64Abs(was1F64Sub(x, target)), "ok") }

program (Op0xA1F64Sub) {
      print("=== Opcode 0xA1: f64.sub (IEEE-754 Float) ===")
      mut as float64: esp_dir = 7.25
      mut as float64: obt_dir = was1F64Sub(10.5, 3.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 1.75
      mut as float64: obt_alg = residualF64(4.25, 6.0)
      print("Algoritmo (Convergence Residual f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
