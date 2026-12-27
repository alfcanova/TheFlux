#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x44: f64.const
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [] -> [f64]
#L Algoritmo Complementar: Fixed-Step Euler Integration
#L ==============================================================================

use Was1Intrinsics

function (eulerStepF64) (as float64: x, as float64: rate) as float64 {
      mut as float64: dt = was1F64Const(0.125)
      emit(nice, x + dt * rate, "ok")
}

program (Op0x44F64Const) {
      print("=== Opcode 0x44: f64.const (f64 Constant) ===")
      mut as float64: esp_dir = 6.25
      mut as float64: obt_dir = was1F64Const(6.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 10.5
      mut as float64: obt_alg = eulerStepF64(10.0, 4.0)
      print("Algoritmo (Euler Integration Step) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
