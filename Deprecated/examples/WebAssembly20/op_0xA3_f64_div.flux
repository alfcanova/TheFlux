#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xA3: f64.div
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Mean Weight Filter f64
#L ==============================================================================

use Was1Intrinsics

function (avg3F64) (as float64: a, as float64: b, as float64: c) as float64 { emit(nice, was1F64Div(was1F64Add(was1F64Add(a, b), c), 4.0), "ok") }

program (Op0xA3F64Div) {
      print("=== Opcode 0xA3: f64.div (IEEE-754 Float) ===")
      mut as float64: esp_dir = 4.5
      mut as float64: obt_dir = was1F64Div(9.0, 2.0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 2.5
      mut as float64: obt_alg = avg3F64(2.5, 3.5, 4.0)
      print("Algoritmo (Mean Weight Filter f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
