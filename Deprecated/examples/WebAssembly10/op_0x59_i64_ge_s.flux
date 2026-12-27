#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x59: i64.ge_s
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i64*] -> [i32]
#L Algoritmo Complementar: Binary Search Right Window
#L ==============================================================================

use Was1Intrinsics

function (countAboveEqual64) (as list of data: xs, as int64: k) as int64 {
      mut as int64: c = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { c = c + was1I64GeS(xs[i] as int64, k); i = i + 1 } } }
      emit(nice, c, "ok")
}

program (Op0x59I64GeS) {
      print("=== Opcode 0x59: i64.ge_s (i64 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I64GeS(100, 100)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 2
      mut as int64: obt_alg = countAboveEqual64([10, 50, 100, 200], 100)
      print("Algoritmo (Binary Search Right Window) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
