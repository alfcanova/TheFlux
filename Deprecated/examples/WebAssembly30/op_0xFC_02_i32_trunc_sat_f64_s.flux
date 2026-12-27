#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x02: i32.trunc_sat_f64_s
#L Secao W3C 2.0: 5.4.8 Misc | Assinatura: [f*] -> [i*]
#L Algoritmo Complementar: Outlier-Safe Binary Search Bucketizer (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFCI32TruncSatF64S) {
      print("=== Opcode 0xFC 0x02: i32.trunc_sat_f64_s ===")
      mut as int64: esp1 = -123; mut as int64: esp2 = -2147483648
      mut as int64: obt1 = was2I32TruncSatF64S(-123.9)
      mut as int64: obt2 = was2I32TruncSatF64S(-100000000000000000000.000000)
      mut as int64: obt_nan = was2I32TruncSatF64S(0.0 /f 0.0)
      print("Direto 1  | Esperado: " + esp1 + " | Obtido: " + obt1 + " | Confere: " + (obt1 == esp1))
      print("Direto 2  | Esperado: " + esp2 + " | Obtido: " + obt2 + " | Confere: " + (obt2 == esp2))
      print("Direto NaN| Esperado: 0 | Obtido: " + obt_nan + " | Confere: " + (obt_nan == 0))
      mut as list of data: xs = [15.9, -4.7, 0.0 /f 0.0, 8.2]
      mut as int64: acc = 0; mut as int64: k = 1
      infinite { route { k > 4 ==> { break } _ ==> { acc = acc + was2I32TruncSatF64S(xs[k] as float64); k = k + 1 } } }
      mut as int64: esp_alg = 19
      print("Algoritmo (Outlier-Safe Binary Search Bucketizer (Search)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
