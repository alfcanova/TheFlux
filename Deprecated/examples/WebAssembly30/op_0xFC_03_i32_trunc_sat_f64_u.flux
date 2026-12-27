#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x03: i32.trunc_sat_f64_u
#L Secao W3C 2.0: 5.4.8 Misc | Assinatura: [f*] -> [i*]
#L Algoritmo Complementar: Clamped Unsigned Hash Index Quantizer (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFCI32TruncSatF64U) {
      print("=== Opcode 0xFC 0x03: i32.trunc_sat_f64_u ===")
      mut as int64: esp1 = 511; mut as int64: esp2 = 0
      mut as int64: obt1 = was2I32TruncSatF64U(511.8)
      mut as int64: obt2 = was2I32TruncSatF64U(-9.5)
      mut as int64: obt_nan = was2I32TruncSatF64U(0.0 /f 0.0)
      print("Direto 1  | Esperado: " + esp1 + " | Obtido: " + obt1 + " | Confere: " + (obt1 == esp1))
      print("Direto 2  | Esperado: " + esp2 + " | Obtido: " + obt2 + " | Confere: " + (obt2 == esp2))
      print("Direto NaN| Esperado: 0 | Obtido: " + obt_nan + " | Confere: " + (obt_nan == 0))
      mut as list of data: xs = [-10.0, 22.9, 7.4, 0.9]
      mut as int64: acc = 0; mut as int64: k = 1
      infinite { route { k > 4 ==> { break } _ ==> { acc = acc + was2I32TruncSatF64U(xs[k] as float64); k = k + 1 } } }
      mut as int64: esp_alg = 29
      print("Algoritmo (Clamped Unsigned Hash Index Quantizer (Hash)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
