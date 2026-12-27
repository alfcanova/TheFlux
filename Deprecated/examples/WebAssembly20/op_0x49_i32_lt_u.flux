#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x49: i32.lt_u
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Ring-Buffer Unsigned Bounds Check
#L ==============================================================================

use Was1Intrinsics

function (countUnderCapU32) (as list of data: xs, as int64: cap) as int64 {
      mut as int64: c = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { c = c + was1I32LtU(xs[i] as int64, cap); i = i + 1 } } }
      emit(nice, c, "ok")
}

program (Op0x49I32LtU) {
      print("=== Opcode 0x49: i32.lt_u (i32 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I32LtU(5, -1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 2
      mut as int64: obt_alg = countUnderCapU32([10, 250, -1, 5], 100)
      print("Algoritmo (Ring-Buffer Unsigned Bounds Check) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
