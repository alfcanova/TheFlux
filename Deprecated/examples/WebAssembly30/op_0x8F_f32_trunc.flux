#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x8F: f32.trunc
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Zero-Toward Fractional Extract f32
#L ==============================================================================

use Was1Intrinsics

function (fracPartF32) (as float64: x) as float64 { emit(nice, was1F32Sub(x, was1F32Trunc(x)), "ok") }

program (Op0x8FF32Trunc) {
      print("=== Opcode 0x8F: f32.trunc (IEEE-754 Float) ===")
      mut as float64: esp_dir = -3.0
      mut as float64: obt_dir = was1F32Trunc(-3.75)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = -0.75
      mut as float64: obt_alg = fracPartF32(-3.75)
      print("Algoritmo (Zero-Toward Fractional Extract f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
