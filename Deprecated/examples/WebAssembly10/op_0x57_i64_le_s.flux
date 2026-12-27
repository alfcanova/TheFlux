#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x57: i64.le_s
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i64*] -> [i32]
#L Algoritmo Complementar: Sorted Non-Decreasing Check
#L ==============================================================================

use Was1Intrinsics

function (isSortedAsc64) (as list of data: xs) as int64 {
      mut as int64: ok = 1
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i >= n ==> { break } _ ==> { route { was1I64LeS(xs[i] as int64, xs[i + 1] as int64) == 0 ==> { ok = 0 } _ ==> {} }; i = i + 1 } } }
      emit(nice, ok, "ok")
}

program (Op0x57I64LeS) {
      print("=== Opcode 0x57: i64.le_s (i64 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I64LeS(-50, 50)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = isSortedAsc64([-20, 0, 5, 10000000000])
      print("Algoritmo (Sorted Non-Decreasing Check) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
