#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x64: f64.gt
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [f64 f64] -> [i32]
#L Algoritmo Complementar: Gradient Peak Detection
#L ==============================================================================

use Was1Intrinsics

program (Op0x64F64Gt) {
      print("=== Opcode 0x64: f64.gt (Float Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1F64Gt(8.5, -2.5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = was1F64Gt(was1F64Mul(3.5, 2.0), 6.5)
      print("Algoritmo (Gradient Peak Detection) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
