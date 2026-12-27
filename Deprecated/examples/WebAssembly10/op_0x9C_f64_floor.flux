#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x9C: f64.floor
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Spatial Grid Floor f64
#L ==============================================================================

use Was1Intrinsics

function (gridFloor64) (as float64: p) as float64 { emit(nice, was1F64Floor(was1F64Mul(p, 0.5)), "ok") }

program (Op0x9CF64Floor) {
      print("=== Opcode 0x9C: f64.floor (IEEE-754 Float) ===")
      mut as float64: esp_dir = -4.0
      mut as float64: obt_dir = was1F64Floor(-3.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 3.0
      mut as float64: obt_alg = gridFloor64(7.5)
      print("Algoritmo (Spatial Grid Floor f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
