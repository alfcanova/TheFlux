#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xD2: ref.func
#L Secao W3C 2.0: 5.4.2 Reference | Assinatura: [] -> [funcref]
#L Algoritmo Complementar: Late-Binding Key Transform & Monotonicity Check (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xD2RefFunc) {
      print("=== Opcode 0xD2: ref.func ===")
      mut as int64: esp_dir = 74
      mut as int64: obt_dir = was2RefFuncLinearCall(10) + was2RefFuncSquareCall(6)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: acc = 0; mut as int64: prev = -1; mut as int64: mono = 1; mut as int64: k = 1
      infinite { route { k > 4 ==> { break } _ ==> { mut as int64: y = was2RefFuncSquareCall(k); route { y < prev ==> { mono = 0 } _ ==> {} }; prev = y; acc = acc + y; k = k + 1 } } }
      mut as int64: esp_alg = 340
      mut as int64: obt_alg = acc * 10 + (mono - 1)
      print("Algoritmo (ref.func Key Transform + Sort Invariant) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
