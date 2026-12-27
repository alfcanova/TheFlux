#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x96: f32.min
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Clamped Lower Envelope f32
#L ==============================================================================

use Was1Intrinsics

function (clampMinF32) (as float64: a, as float64: b, as float64: c) as float64 { emit(nice, was1F32Min(was1F32Min(a, b), c), "ok") }

program (Op0x96F32Min) {
      print("=== Opcode 0x96: f32.min (IEEE-754 Float) ===")
      mut as float64: esp_dir = -2.25
      mut as float64: obt_dir = was1F32Min(4.5, -2.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 1.25
      mut as float64: obt_alg = clampMinF32(5.5, 1.25, 3.5)
      print("Algoritmo (Clamped Lower Envelope f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
