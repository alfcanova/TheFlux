#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x62: f64.ne
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [f64 f64] -> [i32]
#L Algoritmo Complementar: Convergence Non-Zero Delta
#L ==============================================================================

use Was1Intrinsics

program (Op0x62F64Ne) {
      print("=== Opcode 0x62: f64.ne (Float Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1F64Ne(1.0, 2.0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = was1F64Ne(was1F64Sub(5.5, 1.25), 4.0)
      print("Algoritmo (Convergence Non-Zero Delta) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
