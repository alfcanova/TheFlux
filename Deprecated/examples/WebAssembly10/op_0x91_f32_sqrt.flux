#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x91: f32.sqrt
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: 2D Euclidean Distance f32
#L ==============================================================================

use Was1Intrinsics

function (euclid2dF32) (as float64: dx, as float64: dy) as float64 { emit(nice, was1F32Sqrt(was1F32Add(was1F32Mul(dx, dx), was1F32Mul(dy, dy))), "ok") }

program (Op0x91F32Sqrt) {
      print("=== Opcode 0x91: f32.sqrt (IEEE-754 Float) ===")
      mut as float64: esp_dir = 1.5
      mut as float64: obt_dir = was1F32Sqrt(2.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 5.0
      mut as float64: obt_alg = euclid2dF32(3.0, 4.0)
      print("Algoritmo (2D Euclidean Distance f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
