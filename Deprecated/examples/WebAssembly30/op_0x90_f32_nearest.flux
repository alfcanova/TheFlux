#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x90: f32.nearest
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Ties-to-Even Quantizer f32
#L ==============================================================================

use Was1Intrinsics

function (nearestSumF32) (as float64: a, as float64: b) as float64 { emit(nice, was1F32Add(was1F32Nearest(a), was1F32Nearest(b)), "ok") }

program (Op0x90F32Nearest) {
      print("=== Opcode 0x90: f32.nearest (IEEE-754 Float) ===")
      mut as float64: esp_dir = 2.0
      mut as float64: obt_dir = was1F32Nearest(2.5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 6.0
      mut as float64: obt_alg = nearestSumF32(2.5, 3.5)
      print("Algoritmo (Ties-to-Even Quantizer f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
