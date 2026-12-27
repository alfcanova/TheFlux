#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x98: f32.copysign
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Bisection Sign Transfer f32
#L ==============================================================================

use Was1Intrinsics

function (reflectSignF32) (as float64: m, as float64: s) as float64 { emit(nice, was1F32Copysign(m, s), "ok") }

program (Op0x98F32Copysign) {
      print("=== Opcode 0x98: f32.copysign (IEEE-754 Float) ===")
      mut as float64: esp_dir = -12.5
      mut as float64: obt_dir = was1F32Copysign(12.5, -1.0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 6.25
      mut as float64: obt_alg = reflectSignF32(-6.25, 2.0)
      print("Algoritmo (Bisection Sign Transfer f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
