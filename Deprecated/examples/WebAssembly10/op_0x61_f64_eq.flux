#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x61: f64.eq
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [f64 f64] -> [i32]
#L Algoritmo Complementar: Fixed-Point Match f64
#L ==============================================================================

use Was1Intrinsics

program (Op0x61F64Eq) {
      print("=== Opcode 0x61: f64.eq (Float Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1F64Eq(3.75, 3.75)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = was1F64Eq(was1F64Sqrt(6.25), 2.5)
      print("Algoritmo (Fixed-Point Match f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
