#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x95: f32.div
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Weighted Normalized Mean f32
#L ==============================================================================

use Was1Intrinsics

function (normMeanF32) (as float64: s, as float64: w) as float64 { emit(nice, was1F32Div(s, w), "ok") }

program (Op0x95F32Div) {
      print("=== Opcode 0x95: f32.div (IEEE-754 Float) ===")
      mut as float64: esp_dir = 3.75
      mut as float64: obt_dir = was1F32Div(7.5, 2.0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 3.75
      mut as float64: obt_alg = normMeanF32(15.0, 4.0)
      print("Algoritmo (Weighted Normalized Mean f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
