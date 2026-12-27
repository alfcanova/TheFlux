#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x66: f64.ge
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [f64 f64] -> [i32]
#L Algoritmo Complementar: Activation Gate Threshold
#L ==============================================================================

use Was1Intrinsics

program (Op0x66F64Ge) {
      print("=== Opcode 0x66: f64.ge (Float Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1F64Ge(7.5, 3.75)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = was1F64Ge(was1F64Div(9.0, 2.0), 4.5)
      print("Algoritmo (Activation Gate Threshold) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
