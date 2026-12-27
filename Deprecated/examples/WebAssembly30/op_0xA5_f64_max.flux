#L ==============================================================================
#L WebAssembly 1.0 Opcode 0xA5: f64.max
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Norm Bounding Envelope
#L ==============================================================================

use Was1Intrinsics

function (envMaxF64) (as float64: a, as float64: b) as float64 { emit(nice, was1F64Max(a, b), "ok") }

program (Op0xA5F64Max) {
      print("=== Opcode 0xA5: f64.max (IEEE-754 Float) ===")
      mut as float64: esp_dir = 4.5
      mut as float64: obt_dir = was1F64Max(4.5, -2.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 7.75
      mut as float64: obt_alg = envMaxF64(3.25, 7.75)
      print("Algoritmo (Norm Bounding Envelope) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
