#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x9D: f64.trunc
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Fractional Extract f64
#L ==============================================================================

use Was1Intrinsics

function (fracF64) (as float64: x) as float64 { emit(nice, was1F64Sub(x, was1F64Trunc(x)), "ok") }

program (Op0x9DF64Trunc) {
      print("=== Opcode 0x9D: f64.trunc (IEEE-754 Float) ===")
      mut as float64: esp_dir = -3.0
      mut as float64: obt_dir = was1F64Trunc(-3.75)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 0.625
      mut as float64: obt_alg = fracF64(12.625)
      print("Algoritmo (Fractional Extract f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
