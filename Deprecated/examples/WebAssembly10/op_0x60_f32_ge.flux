#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x60: f32.ge
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [f32 f32] -> [i32]
#L Algoritmo Complementar: Threshold Classifier f32
#L ==============================================================================

use Was1Intrinsics

program (Op0x60F32Ge) {
      print("=== Opcode 0x60: f32.ge (Float Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1F32Ge(4.5, 2.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = was1F32Ge(was1F32Sqrt(2.25), 1.5)
      print("Algoritmo (Threshold Classifier f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
