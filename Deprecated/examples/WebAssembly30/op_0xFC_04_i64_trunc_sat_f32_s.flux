#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x04: i64.trunc_sat_f32_s
#L Secao W3C 2.0: 5.4.8 Misc | Assinatura: [f*] -> [i*]
#L Algoritmo Complementar: Fixed-Point Timestamp Sort Key Quantizer (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFCI64TruncSatF32S) {
      print("=== Opcode 0xFC 0x04: i64.trunc_sat_f32_s ===")
      mut as int64: esp1 = -99; mut as int64: esp2 = 9223372036854775807
      mut as int64: obt1 = was2I64TruncSatF32S(-99.4)
      mut as int64: obt2 = was2I64TruncSatF32S(1000000000000000019884624838656.000000)
      mut as int64: obt_nan = was2I64TruncSatF32S(0.0 /f 0.0)
      print("Direto 1  | Esperado: " + esp1 + " | Obtido: " + obt1 + " | Confere: " + (obt1 == esp1))
      print("Direto 2  | Esperado: " + esp2 + " | Obtido: " + obt2 + " | Confere: " + (obt2 == esp2))
      print("Direto NaN| Esperado: 0 | Obtido: " + obt_nan + " | Confere: " + (obt_nan == 0))
      mut as list of data: xs = [100.8, -50.9, 25.1, 10.9]
      mut as int64: acc = 0; mut as int64: k = 1
      infinite { route { k > 4 ==> { break } _ ==> { acc = acc + was2I64TruncSatF32S(xs[k] as float64); k = k + 1 } } }
      mut as int64: esp_alg = 85
      print("Algoritmo (Fixed-Point Timestamp Sort Key Quantizer (Sort)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
