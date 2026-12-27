#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x5B: v128.store64_lane
#L Secao W3C 2.0: 5.4.8 SIMD MemLane | Assinatura: [i32, v128, lane] -> []
#L Algoritmo Complementar: 64-bit Hash Digest Lane Scatter Flush (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD5BV128Store64Lane) {
      print("=== Opcode 0xFD 0x5B: v128.store64_lane ===")
      was2V128SetI64(0, 0, 10)
      was2V128SetI64(0, 1, 4242)
      was2SimdV128Store64Lane(80, 0, 1)
      mut as int64: esp_dir = 4242
      mut as int64: obt_dir = was2BulkMemRead8(80) + was2BulkMemRead8(81) * 256
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdV128Store64Lane(96, 0, 1)
      mut as int64: match_ok = 0; route { was2BulkMemRead8(80) == was2BulkMemRead8(96) ==> { match_ok = 1 } _ ==> {} }
      print("Algoritmo (64-bit Hash Digest Lane Scatter Flush (Hash)) | Esperado: 1 | Obtido: " + match_ok + " | Confere: " + (match_ok == 1))
}
