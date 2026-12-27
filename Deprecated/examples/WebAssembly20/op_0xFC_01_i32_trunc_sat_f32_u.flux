#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x01: i32.trunc_sat_f32_u
#L Secao W3C 2.0: 5.4.8 Misc | Assinatura: [f*] -> [i*]
#L Algoritmo Complementar: Clamp-Safe Histogram Bin Indexer (Hash/Hist)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFCI32TruncSatF32U) {
      print("=== Opcode 0xFC 0x01: i32.trunc_sat_f32_u ===")
      mut as int64: esp1 = 250; mut as int64: esp2 = 4294967295
      mut as int64: obt1 = was2I32TruncSatF32U(250.75)
      mut as int64: obt2 = was2I32TruncSatF32U(100000000000000000000.000000)
      mut as int64: obt_nan = was2I32TruncSatF32U(0.0 /f 0.0)
      print("Direto 1  | Esperado: " + esp1 + " | Obtido: " + obt1 + " | Confere: " + (obt1 == esp1))
      print("Direto 2  | Esperado: " + esp2 + " | Obtido: " + obt2 + " | Confere: " + (obt2 == esp2))
      print("Direto NaN| Esperado: 0 | Obtido: " + obt_nan + " | Confere: " + (obt_nan == 0))
      mut as list of data: xs = [-15.5, 4.9, 12.2, 3.1]
      mut as int64: acc = 0; mut as int64: k = 1
      infinite { route { k > 4 ==> { break } _ ==> { acc = acc + was2I32TruncSatF32U(xs[k] as float64); k = k + 1 } } }
      mut as int64: esp_alg = 19
      print("Algoritmo (Clamp-Safe Histogram Bin Indexer (Hash/Hist)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
