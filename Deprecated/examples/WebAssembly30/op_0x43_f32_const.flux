#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x43: f32.const
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [] -> [f32]
#L Algoritmo Complementar: EMA Low-Pass Coefficient
#L ==============================================================================

use Was1Intrinsics

function (emaStepF32) (as float64: prev_v, as float64: sample) as float64 {
      mut as float64: alpha = was1F32Const(0.25)
      mut as float64: one_m = was1F32Const(0.75)
      emit(nice, was1F32Add(was1F32Mul(alpha, sample), was1F32Mul(one_m, prev_v)), "ok")
}

program (Op0x43F32Const) {
      print("=== Opcode 0x43: f32.const (f32 Constant) ===")
      mut as float64: esp_dir = 1.25
      mut as float64: obt_dir = was1F32Const(1.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 11.0
      mut as float64: obt_alg = emaStepF32(8.0, 20.0)
      print("Algoritmo (Exponential Moving Avg f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
