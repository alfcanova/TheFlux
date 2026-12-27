#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xA2: f64.mul
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Dot Product f64
#L ==============================================================================

use Was1Intrinsics

function (dot2F64) (as float64: a, as float64: b, as float64: c, as float64: d) as float64 { emit(nice, was1F64Add(was1F64Mul(a, c), was1F64Mul(b, d)), "ok") }

program (Op0xA2F64Mul) {
      print("=== Opcode 0xA2: f64.mul (IEEE-754 Float) ===")
      mut as float64: esp_dir = 11.25
      mut as float64: obt_dir = was1F64Mul(2.5, 4.5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 11.0
      mut as float64: obt_alg = dot2F64(1.5, 2.5, 4.0, 2.0)
      print("Algoritmo (Dot Product f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
