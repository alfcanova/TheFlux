#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x94: f32.mul
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Vector Dot Product 2D f32
#L ==============================================================================

use Was1Intrinsics

function (dot2F32) (as float64: x1, as float64: y1, as float64: x2, as float64: y2) as float64 { emit(nice, was1F32Add(was1F32Mul(x1, x2), was1F32Mul(y1, y2)), "ok") }

program (Op0x94F32Mul) {
      print("=== Opcode 0x94: f32.mul (IEEE-754 Float) ===")
      mut as float64: esp_dir = 3.75
      mut as float64: obt_dir = was1F32Mul(2.5, 1.5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 10.0
      mut as float64: obt_alg = dot2F32(2.0, 1.5, 3.5, 2.0)
      print("Algoritmo (Vector Dot Product 2D f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
