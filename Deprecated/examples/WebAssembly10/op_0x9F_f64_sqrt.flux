#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x9F: f64.sqrt
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Pythagorean Shortest Edge
#L ==============================================================================

use Was1Intrinsics

function (hypot345) (as float64: a, as float64: b) as float64 { emit(nice, was1F64Sqrt(was1F64Add(was1F64Mul(a, a), was1F64Mul(b, b))), "ok") }

program (Op0x9FF64Sqrt) {
      print("=== Opcode 0x9F: f64.sqrt (IEEE-754 Float) ===")
      mut as float64: esp_dir = 1.5
      mut as float64: obt_dir = was1F64Sqrt(2.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 10.0
      mut as float64: obt_alg = hypot345(6.0, 8.0)
      print("Algoritmo (Pythagorean Shortest Edge) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
