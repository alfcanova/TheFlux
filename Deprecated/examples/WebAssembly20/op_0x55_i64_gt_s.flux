#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x55: i64.gt_s
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i64*] -> [i32]
#L Algoritmo Complementar: Max Subarray / Sort Key
#L ==============================================================================

use Was1Intrinsics

function (maxSigned64) (as list of data: xs) as int64 {
      mut as int64: m = xs[1] as int64
      mut as int64: i = 2
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { route { was1I64GtS(xs[i] as int64, m) == 1 ==> { m = xs[i] as int64 } _ ==> {} }; i = i + 1 } } }
      emit(nice, m, "ok")
}

program (Op0x55I64GtS) {
      print("=== Opcode 0x55: i64.gt_s (i64 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I64GtS(9000000000, -1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 5000000000
      mut as int64: obt_alg = maxSigned64([-100, 5000000000, 2500])
      print("Algoritmo (Max Subarray / Sort Key) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
