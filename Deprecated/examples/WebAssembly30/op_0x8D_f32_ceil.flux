#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x8D: f32.ceil
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Grid Bucket Ceil f32
#L ==============================================================================

use Was1Intrinsics

function (ceilCountF32) (as float64: x) as float64 { emit(nice, was1F32Ceil(x), "ok") }

program (Op0x8DF32Ceil) {
      print("=== Opcode 0x8D: f32.ceil (IEEE-754 Float) ===")
      mut as float64: esp_dir = -3.0
      mut as float64: obt_dir = was1F32Ceil(-3.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 3.0
      mut as float64: obt_alg = ceilCountF32(2.125)
      print("Algoritmo (Grid Bucket Ceil f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
