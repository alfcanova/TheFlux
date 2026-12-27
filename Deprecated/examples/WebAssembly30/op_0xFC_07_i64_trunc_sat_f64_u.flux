#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x07: i64.trunc_sat_f64_u
#L Secao W3C 2.0: 5.4.8 Misc | Assinatura: [f*] -> [i*]
#L Algoritmo Complementar: Unsigned 64-bit Clamped Rate Limiter (Hash/Counter)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFCI64TruncSatF64U) {
      print("=== Opcode 0xFC 0x07: i64.trunc_sat_f64_u ===")
      mut as int64: esp1 = 1024; mut as int64: esp2 = -1
      mut as int64: obt1 = was2I64TruncSatF64U(1024.9)
      mut as int64: obt2 = was2I64TruncSatF64U(1000000000000000019884624838656.000000)
      mut as int64: obt_nan = was2I64TruncSatF64U(0.0 /f 0.0)
      print("Direto 1  | Esperado: " + esp1 + " | Obtido: " + obt1 + " | Confere: " + (obt1 == esp1))
      print("Direto 2  | Esperado: " + esp2 + " | Obtido: " + obt2 + " | Confere: " + (obt2 == esp2))
      print("Direto NaN| Esperado: 0 | Obtido: " + obt_nan + " | Confere: " + (obt_nan == 0))
      mut as list of data: xs = [-99.0, 40.7, 60.9, 5.2]
      mut as int64: acc = 0; mut as int64: k = 1
      infinite { route { k > 4 ==> { break } _ ==> { acc = acc + was2I64TruncSatF64U(xs[k] as float64); k = k + 1 } } }
      mut as int64: esp_alg = 105
      print("Algoritmo (Unsigned 64-bit Clamped Rate Limiter (Hash/Counter)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
