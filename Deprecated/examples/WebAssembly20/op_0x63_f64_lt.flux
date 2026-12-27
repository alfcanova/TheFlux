#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x63: f64.lt
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [f64 f64] -> [i32]
#L Algoritmo Complementar: A-Star Heuristic Order
#L ==============================================================================

use Was1Intrinsics

program (Op0x63F64Lt) {
      print("=== Opcode 0x63: f64.lt (Float Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1F64Lt(1.25, 3.5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = was1F64Lt(was1F64Add(1.5, 2.0), 4.0)
      print("Algoritmo (A-Star Heuristic Order) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
