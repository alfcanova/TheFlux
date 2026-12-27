#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x08: memory.init
#L Secao W3C 2.0: 5.4.8 Bulk Memory | Assinatura: [i32, i32, i32] -> []
#L Algoritmo Complementar: Passive ROM Bootstrap + FNV-1a Hash Computation (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFC08MemoryInit) {
      print("=== Opcode 0xFC 0x08: memory.init ===")
      was2MemoryInitPassiveSlice(16, 0, 8)
      mut as int64: esp_dir = 87
      mut as int64: obt_dir = was2BulkMemRead8(16)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      #L Algoritmo: FNV-1a Hash dos 8 bytes de segmento passivo inicializados na RAM
      mut as int64: h = 2166136261; mut as int64: i = 0
      infinite { route { i >= 8 ==> { break } _ ==> { h = ((h ^ was2BulkMemRead8(16 + i)) * 16777619) & 4294967295; i = i + 1 } } }
      mut as int64: esp_alg = 742240584
      print("Algoritmo (Passive ROM FNV-1a Hash) | Esperado: " + esp_alg + " | Obtido: " + h + " | Confere: " + (h == esp_alg))
}
