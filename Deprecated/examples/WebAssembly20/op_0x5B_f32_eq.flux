#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x5B: f32.eq
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [f32 f32] -> [i32]
#L Algoritmo Complementar: Fixed-Point Convergence f32
#L ==============================================================================

use Was1Intrinsics

program (Op0x5BF32Eq) {
      print("=== Opcode 0x5B: f32.eq (Float Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1F32Eq(2.5, 2.5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = was1F32Eq(was1F32Add(1.25, 1.25), 2.5)
      print("Algoritmo (Fixed-Point Convergence f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
