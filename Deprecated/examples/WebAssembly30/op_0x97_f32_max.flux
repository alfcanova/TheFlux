#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x97: f32.max
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: ReLU / Envelope Peak f32
#L ==============================================================================

use Was1Intrinsics

function (reluMaxF32) (as float64: x) as float64 { emit(nice, was1F32Max(x, 0.0), "ok") }

program (Op0x97F32Max) {
      print("=== Opcode 0x97: f32.max (IEEE-754 Float) ===")
      mut as float64: esp_dir = 4.5
      mut as float64: obt_dir = was1F32Max(4.5, -2.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 0.0
      mut as float64: obt_alg = reluMaxF32(-3.5)
      print("Algoritmo (ReLU / Envelope Peak f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
