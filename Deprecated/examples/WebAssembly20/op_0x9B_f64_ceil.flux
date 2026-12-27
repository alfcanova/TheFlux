#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x9B: f64.ceil
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f64*] -> [f64]
#L Algoritmo Complementar: Interval Bucket Ceil f64
#L ==============================================================================

use Was1Intrinsics

function (bucketsCeil64) (as float64: n) as float64 { emit(nice, was1F64Ceil(was1F64Div(n, 4.0)), "ok") }

program (Op0x9BF64Ceil) {
      print("=== Opcode 0x9B: f64.ceil (IEEE-754 Float) ===")
      mut as float64: esp_dir = -3.0
      mut as float64: obt_dir = was1F64Ceil(-3.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 4.0
      mut as float64: obt_alg = bucketsCeil64(13.0)
      print("Algoritmo (Interval Bucket Ceil f64) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
