#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x93: f32.sub
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Forward Difference f32
#L ==============================================================================

use Was1Intrinsics

function (diffErrorF32) (as float64: a, as float64: b) as float64 { emit(nice, was1F32Abs(was1F32Sub(a, b)), "ok") }

program (Op0x93F32Sub) {
      print("=== Opcode 0x93: f32.sub (IEEE-754 Float) ===")
      mut as float64: esp_dir = 6.25
      mut as float64: obt_dir = was1F32Sub(9.5, 3.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 3.75
      mut as float64: obt_alg = diffErrorF32(2.5, 6.25)
      print("Algoritmo (Forward Difference f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
