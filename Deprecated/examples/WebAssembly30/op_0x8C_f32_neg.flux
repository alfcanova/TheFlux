#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x8C: f32.neg
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Gradient Reflection f32
#L ==============================================================================

use Was1Intrinsics

function (reflectF32) (as float64: g) as float64 { emit(nice, was1F32Neg(was1F32Abs(g)), "ok") }

program (Op0x8CF32Neg) {
      print("=== Opcode 0x8C: f32.neg (IEEE-754 Float) ===")
      mut as float64: esp_dir = -3.25
      mut as float64: obt_dir = was1F32Neg(3.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = -5.5
      mut as float64: obt_alg = reflectF32(-5.5)
      print("Algoritmo (Gradient Reflection f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
