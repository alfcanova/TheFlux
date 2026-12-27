#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xD1: ref.is_null
#L Secao W3C 2.0: 5.4.2 Reference | Assinatura: [reftype] -> [i32]
#L Algoritmo Complementar: Trap-Free Null-Guarded Callback Table Search
#L ==============================================================================

use Was2Intrinsics

program (Op0xD1RefIsNull) {
      print("=== Opcode 0xD1: ref.is_null ===")
      mut as int64: esp_dir = 10
      mut as int64: obt_dir = was2RefIsNullFunc(0) * 10 + was2RefIsNullFunc(1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2TableFuncSet(0, 0); was2TableFuncSet(1, 0); was2TableFuncSet(2, 2); was2TableFuncSet(3, 1)
      mut as int64: first_hit = -1; mut as int64: i = 0
      infinite { route { i >= 4 ==> { break } _ ==> { route { was2TableFuncGetIsNull(i) == 0 and first_hit < 0 ==> { first_hit = was2TableFuncCall(i, 5) } _ ==> {} }; i = i + 1 } } }
      mut as int64: esp_alg = 26
      mut as int64: obt_alg = first_hit
      print("Algoritmo (Guarded First Non-Null Handler Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
