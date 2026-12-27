#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xA4: f64.min
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Dijkstra Min Relax f64
#L ==============================================================================

use Was1Intrinsics

function (relaxMinF64) (as float64: d, as float64: edge) as float64 { emit(nice, was1F64Min(d, edge), "ok") }

program (Op0xA4F64Min) {
      print("=== Opcode 0xA4: f64.min (IEEE-754 Float) ===")
      mut as float64: esp_dir = -2.25
      mut as float64: obt_dir = was1F64Min(4.5, -2.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 6.25
      mut as float64: obt_alg = relaxMinF64(9.5, 6.25)
      print("Algoritmo (Dijkstra Min Relax f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
