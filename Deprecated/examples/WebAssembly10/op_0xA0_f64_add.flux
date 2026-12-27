#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xA0: f64.add
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Trapezoidal Integration Step
#L ==============================================================================

use Was1Intrinsics

function (trapAreaF64) (as float64: a, as float64: b, as float64: h) as float64 { emit(nice, was1F64Mul(was1F64Add(a, b), was1F64Mul(0.5, h)), "ok") }

program (Op0xA0F64Add) {
      print("=== Opcode 0xA0: f64.add (IEEE-754 Float) ===")
      mut as float64: esp_dir = 7.75
      mut as float64: obt_dir = was1F64Add(3.5, 4.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 12.0
      mut as float64: obt_alg = trapAreaF64(2.5, 5.5, 3.0)
      print("Algoritmo (Trapezoidal Integration Step) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
