#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x92: f32.add
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Dot Product Accumulator f32
#L ==============================================================================

use Was1Intrinsics

function (sumVec3F32) (as float64: a, as float64: b, as float64: c) as float64 { emit(nice, was1F32Add(was1F32Add(a, b), c), "ok") }

program (Op0x92F32Add) {
      print("=== Opcode 0x92: f32.add (IEEE-754 Float) ===")
      mut as float64: esp_dir = 3.75
      mut as float64: obt_dir = was1F32Add(1.5, 2.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 8.0
      mut as float64: obt_alg = sumVec3F32(1.25, 2.5, 4.25)
      print("Algoritmo (Dot Product Accumulator f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
