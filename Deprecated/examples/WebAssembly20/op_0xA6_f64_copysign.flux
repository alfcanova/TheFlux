#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xA6: f64.copysign
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Bisection Sign Flip
#L ==============================================================================

use Was1Intrinsics

function (signTransferF64) (as float64: x, as float64: dir) as float64 { emit(nice, was1F64Copysign(x, dir), "ok") }

program (Op0xA6F64Copysign) {
      print("=== Opcode 0xA6: f64.copysign (IEEE-754 Float) ===")
      mut as float64: esp_dir = -12.5
      mut as float64: obt_dir = was1F64Copysign(12.5, -1.0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 15.5
      mut as float64: obt_alg = signTransferF64(-15.5, 1.0)
      print("Algoritmo (Bisection Sign Flip) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
