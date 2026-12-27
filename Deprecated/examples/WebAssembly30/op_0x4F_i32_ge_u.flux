#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x4F: i32.ge_u
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Unsigned Threshold Filter
#L ==============================================================================

use Was1Intrinsics

function (countGeU32) (as list of data: xs, as int64: thr) as int64 {
      mut as int64: c = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { c = c + was1I32GeU(xs[i] as int64, thr); i = i + 1 } } }
      emit(nice, c, "ok")
}

program (Op0x4FI32GeU) {
      print("=== Opcode 0x4F: i32.ge_u (i32 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I32GeU(3000000000, 100)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 2
      mut as int64: obt_alg = countGeU32([50, 3000000000, 1000, 4000000000], 3000000000)
      print("Algoritmo (Unsigned Threshold Filter) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
