#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xD0: ref.null func
#L Secao W3C 2.0: 5.4.2 Reference | Assinatura: [] -> [funcref]
#L Algoritmo Complementar: Null Tombstone Clearing in Dynamic Handler Registry (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xD0RefNull) {
      print("=== Opcode 0xD0: ref.null func ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was2RefNullFuncIsNull()
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2TableFuncSet(0, 1); was2TableFuncSet(1, 2); was2TableFuncSet(2, 1)
      was2TableFuncSet(1, 0)
      mut as int64: esp_alg = 2
      mut as int64: obt_alg = (1 - was2TableFuncGetIsNull(0)) + (1 - was2TableFuncGetIsNull(1)) + (1 - was2TableFuncGetIsNull(2))
      print("Algoritmo (Tombstone Hash Slot Eviction) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
