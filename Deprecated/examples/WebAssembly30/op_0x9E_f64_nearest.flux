#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x9E: f64.nearest
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Banker Rounding Sum f64
#L ==============================================================================

use Was1Intrinsics

function (nearestPairSum) (as float64: a, as float64: b) as float64 { emit(nice, was1F64Add(was1F64Nearest(a), was1F64Nearest(b)), "ok") }

program (Op0x9EF64Nearest) {
      print("=== Opcode 0x9E: f64.nearest (IEEE-754 Float) ===")
      mut as float64: esp_dir = 4.0
      mut as float64: obt_dir = was1F64Nearest(3.5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 6.0
      mut as float64: obt_alg = nearestPairSum(2.5, 3.5)
      print("Algoritmo (Banker Rounding Sum f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
