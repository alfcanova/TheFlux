#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x0F: table.grow
#L Secao W3C 2.0: 5.4.8 Bulk Table | Assinatura: [reftype, i32] -> [i32]
#L Algoritmo Complementar: Dynamic Callback Table Arena Expansion (Hash Buckets)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFC0FTableGrow) {
      print("=== Opcode 0xFC 0x0F: table.grow ===")
      mut as int64: prev = was2TableFuncGrow(4)
      mut as int64: cur = was2TableFuncSize()
      print("Direto    | Esperado: 8 | Obtido: " + prev + " | Confere: " + (prev == 8))
      was2TableFuncSet(9, 2)
      mut as int64: esp_alg = 1237
      mut as int64: obt_alg = cur * 100 + was2TableFuncCall(9, 6)
      print("Algoritmo (Dynamic Table Arena Resize) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
