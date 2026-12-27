#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x09: data.drop
#L Secao W3C 2.0: 5.4.8 Bulk Memory | Assinatura: [] -> []
#L Algoritmo Complementar: ROM Segment Lifecycle Init-and-Release (Boot Hash Check)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFC09DataDrop) {
      print("=== Opcode 0xFC 0x09: data.drop ===")
      was2BulkInitPassiveBanner(32)
      mut as int64: ok_drop = was2MemoryDataDrop()
      mut as int64: esp_dir = 1
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + ok_drop + " | Confere: " + (ok_drop == esp_dir))
      mut as int64: csum = 0; mut as int64: k = 0
      infinite { route { k >= 8 ==> { break } _ ==> { csum = csum + was2BulkMemRead8(32 + k); k = k + 1 } } }
      mut as int64: esp_alg = 501
      print("Algoritmo (Init + data.drop ROM Checksum) | Esperado: " + esp_alg + " | Obtido: " + csum + " | Confere: " + (csum == esp_alg))
}
