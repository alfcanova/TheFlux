#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x4D: i32.le_u
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Bounds Verification U32
#L ==============================================================================

use Was1Intrinsics

function (allInRangeU32) (as list of data: xs, as int64: max_u) as int64 {
      mut as int64: ok = 1
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { route { was1I32LeU(xs[i] as int64, max_u) == 0 ==> { ok = 0 } _ ==> {} }; i = i + 1 } } }
      emit(nice, ok, "ok")
}

program (Op0x4DI32LeU) {
      print("=== Opcode 0x4D: i32.le_u (i32 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I32LeU(100, 4000000000)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = allInRangeU32([0, 64, 255], 255)
      print("Algoritmo (Bounds Verification U32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
