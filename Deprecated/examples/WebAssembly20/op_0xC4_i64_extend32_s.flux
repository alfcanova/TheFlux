#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xC4: i64.extend32_s
#L Secao W3C 2.0: 5.4.7 Numeric | Assinatura: [i64] -> [i64]
#L Algoritmo Complementar: B-Tree 32-bit Relative Block Offset Resolver (Search)
#L ==============================================================================

use Was2Intrinsics

program (Op0xC4I64Extend32S) {
      print("=== Opcode 0xC4: i64.extend32_s ===")
      mut as int64: esp_dir = -96
      mut as int64: obt_dir = was2I64Extend32S(4294967200)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: base_blk = 10000000000
      mut as int64: blk1 = base_blk + was2I64Extend32S(4294966296)
      mut as int64: blk2 = blk1 + was2I64Extend32S(250)
      mut as int64: esp_alg = 9999999250
      mut as int64: obt_alg = blk2
      print("Algoritmo (B-Tree Block Pointer Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
