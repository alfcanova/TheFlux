#L ==============================================================================
#L WebAssembly 2.0 Opcode 0x25: table.get
#L Secao W3C 2.0: 5.4.5 Table | Assinatura: [i32] -> [reftype]
#L Algoritmo Complementar: Sparse Jump-Table Handler Inspection (Hash Bucket Guard)
#L ==============================================================================

use Was2Intrinsics

program (Op0x25TableGet) {
      print("=== Opcode 0x25: table.get ===")
      was2TableFuncSet(2, 2)
      mut as int64: esp_dir = 0
      mut as int64: obt_dir = was2TableFuncGetIsNull(2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      #L Algoritmo: inspeciona slots 0..4 da tabela funcref e soma callbacks ativos vs nulos
      was2TableFuncSet(0, 1); was2TableFuncSet(1, 0); was2TableFuncSet(3, 0); was2TableFuncSet(4, 1)
      mut as int64: score = 0; mut as int64: i = 0
      infinite { route { i >= 5 ==> { break } _ ==> { route { was2TableFuncGetIsNull(i) == 0 ==> { score = score + was2TableFuncCall(i, 4) } _ ==> { score = score - 1 } }; i = i + 1 } } }
      mut as int64: esp_alg = 53
      mut as int64: obt_alg = score
      print("Algoritmo (Sparse Jump-Table Hash Guard) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
