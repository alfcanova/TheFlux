#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x00: i32.trunc_sat_f32_s
#L Secao W3C 2.0: 5.4.8 Misc | Assinatura: [f*] -> [i*]
#L Algoritmo Complementar: 2D A* Float Heuristic Grid Clamping (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFCI32TruncSatF32S) {
      print("=== Opcode 0xFC 0x00: i32.trunc_sat_f32_s ===")
      mut as int64: esp1 = -42; mut as int64: esp2 = 2147483647
      mut as int64: obt1 = was2I32TruncSatF32S(-42.9)
      mut as int64: obt2 = was2I32TruncSatF32S(100000000000000000000.000000)
      mut as int64: obt_nan = was2I32TruncSatF32S(0.0 /f 0.0)
      print("Direto 1  | Esperado: " + esp1 + " | Obtido: " + obt1 + " | Confere: " + (obt1 == esp1))
      print("Direto 2  | Esperado: " + esp2 + " | Obtido: " + obt2 + " | Confere: " + (obt2 == esp2))
      print("Direto NaN| Esperado: 0 | Obtido: " + obt_nan + " | Confere: " + (obt_nan == 0))
      mut as list of data: xs = [12.7, -9.8, 5.9, -12.1]
      mut as int64: acc = 0; mut as int64: k = 1
      infinite { route { k > 4 ==> { break } _ ==> { acc = acc + was2I32TruncSatF32S(xs[k] as float64); k = k + 1 } } }
      mut as int64: esp_alg = -4
      print("Algoritmo (2D A* Float Heuristic Grid Clamping (Path)) | Esperado: " + esp_alg + " | Obtido: " + acc + " | Confere: " + (acc == esp_alg))
}
