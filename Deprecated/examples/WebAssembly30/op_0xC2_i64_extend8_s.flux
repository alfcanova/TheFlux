#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xC2: i64.extend8_s
#L Secao W3C 2.0: 5.4.7 Numeric | Assinatura: [i64] -> [i64]
#L Algoritmo Complementar: Compact 64-bit Trie Cursor Jump Decoder (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xC2I64Extend8S) {
      print("=== Opcode 0xC2: i64.extend8_s ===")
      mut as int64: esp_dir = -6
      mut as int64: obt_dir = was2I64Extend8S(250)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as list of data: jumps = [16, 252, 8, 254, 4]
      mut as int64: cursor = 1000; mut as int64: i = 1
      infinite { route { i > 5 ==> { break } _ ==> { cursor = cursor + was2I64Extend8S(jumps[i] as int64); i = i + 1 } } }
      mut as int64: esp_alg = 1022
      mut as int64: obt_alg = cursor
      print("Algoritmo (Trie 64-bit Cursor Offset Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
