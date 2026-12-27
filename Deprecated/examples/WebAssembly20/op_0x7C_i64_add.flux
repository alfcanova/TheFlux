#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x7C: i64.add
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Prefix Sum Accumulation 64-bit
#L ==============================================================================

use Was1Intrinsics

function (sum64List) (as list of data: xs) as int64 {
      mut as int64: s = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { s = was1I64Add(s, xs[i] as int64); i = i + 1 } } }
      emit(nice, s, "ok")
}

program (Op0x7CI64Add) {
      print("=== Opcode 0x7C: i64.add (Integer ALU) ===")
      mut as int64: esp_dir = 8000000000
      mut as int64: obt_dir = was1I64Add(5000000000, 3000000000)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 6000000000
      mut as int64: obt_alg = sum64List([1000000000, 2000000000, 3000000000])
      print("Algoritmo (Prefix Sum Accumulation 64-bit) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
