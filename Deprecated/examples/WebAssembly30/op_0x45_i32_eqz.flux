#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x45: i32.eqz
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Zero-Sentinel List Search
#L ==============================================================================

use Was1Intrinsics

function (countZeros32) (as list of data: xs) as int64 {
      mut as int64: c = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { c = c + was1I32Eqz(xs[i] as int64); i = i + 1 } } }
      emit(nice, c, "ok")
}

program (Op0x45I32Eqz) {
      print("=== Opcode 0x45: i32.eqz (i32 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I32Eqz(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 3
      mut as int64: obt_alg = countZeros32([4, 0, 9, 0, 0, 2])
      print("Algoritmo (Zero-Sentinel List Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
