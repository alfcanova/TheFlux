#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x06: i64.trunc_sat_f64_s
#L Secao W3C 2.0: 5.4.8 Misc | Assinatura: [f*] -> [i*]
#L Algoritmo Complementar: Dynamic-Range Scoreboard Sorting Clamp (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFCI64TruncSatF64S) {
      print("=== Opcode 0xFC 0x06: i64.trunc_sat_f64_s ===")
      mut as int64: esp1 = -512; mut as int64: esp2 = 9223372036854775807
      mut as int64: obt1 = was2I64TruncSatF64S(-512.75)
      mut as int64: obt2 = was2I64TruncSatF64S(1000000000000000019884624838656.000000)
      mut as int64: obt_nan = was2I64TruncSatF64S(0.0 /f 0.0)
      print("Direto 1  | Esperado: " + esp1 + " | Obtido: " + obt1 + " | Confere: " + (obt1 == esp1))
      print("Direto 2  | Esperado: " + esp2 + " | Obtido: " + obt2 + " | Confere: " + (obt2 == esp2))
      print("Direto NaN| Esperado: 0 | Obtido: " + obt_nan + " | Confere: " + (obt_nan == 0))
      mut as list of data: xs = [5000.9, -250.6, 125.2, -10.9]
      mut as int64: acc = 0; mut as int64: k = 1
      infinite { route { k > 4 ==> { break } _ ==> { acc = acc + was2I64TruncSatF64S(xs[k] as float64); k = k + 1 } } }
      mut as int64: esp_alg = 4865
      print("Algoritmo (Dynamic-Range Scoreboard Sorting Clamp (Sort)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
