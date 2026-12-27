#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x65: f64.le
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [f64 f64] -> [i32]
#L Algoritmo Complementar: Epsilon Bound Check
#L ==============================================================================

use Was1Intrinsics

program (Op0x65F64Le) {
      print("=== Opcode 0x65: f64.le (Float Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1F64Le(2.25, 2.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = was1F64Le(was1F64Abs(-1.25), 1.25)
      print("Algoritmo (Epsilon Bound Check) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
