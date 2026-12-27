#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x5A: v128.store32_lane
#L Secao W3C 2.0: 5.4.8 SIMD MemLane | Assinatura: [i32, v128, lane] -> []
#L Algoritmo Complementar: 32-bit Graph Distance Scatter Flush (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD5AV128Store32Lane) {
      print("=== Opcode 0xFD 0x5A: v128.store32_lane ===")
      was2V128SetI32(0, 0, 10)
      was2V128SetI32(0, 1, 20)
      was2V128SetI32(0, 2, 999)
      was2V128SetI32(0, 3, 40)
      was2SimdV128Store32Lane(80, 0, 2)
      mut as int64: esp_dir = 999
      mut as int64: obt_dir = was2BulkMemRead8(80) + was2BulkMemRead8(81) * 256
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdV128Store32Lane(96, 0, 2)
      mut as int64: match_ok = 0; route { was2BulkMemRead8(80) == was2BulkMemRead8(96) ==> { match_ok = 1 } _ ==> {} }
      print("Algoritmo (32-bit Graph Distance Scatter Flush (Path)) | Esperado: 1 | Obtido: " + match_ok + " | Confere: " + (match_ok == 1))
}
