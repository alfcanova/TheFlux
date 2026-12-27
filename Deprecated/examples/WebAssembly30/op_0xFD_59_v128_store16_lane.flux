#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x59: v128.store16_lane
#L Secao W3C 2.0: 5.4.8 SIMD MemLane | Assinatura: [i32, v128, lane] -> []
#L Algoritmo Complementar: 16-bit Sparse Slot Scatter Flush (Sort)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD59V128Store16Lane) {
      print("=== Opcode 0xFD 0x59: v128.store16_lane ===")
      was2V128SetI16(0, 0, 100)
      was2V128SetI16(0, 1, 200)
      was2V128SetI16(0, 2, 500)
      was2V128SetI16(0, 3, 0)
      was2V128SetI16(0, 4, 0)
      was2V128SetI16(0, 5, 0)
      was2V128SetI16(0, 6, 0)
      was2V128SetI16(0, 7, 0)
      was2SimdV128Store16Lane(80, 0, 2)
      mut as int64: esp_dir = 500
      mut as int64: obt_dir = was2BulkMemRead8(80) + was2BulkMemRead8(81) * 256
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdV128Store16Lane(96, 0, 2)
      mut as int64: match_ok = 0; route { was2BulkMemRead8(80) == was2BulkMemRead8(96) ==> { match_ok = 1 } _ ==> {} }
      print("Algoritmo (16-bit Sparse Slot Scatter Flush (Sort)) | Esperado: 1 | Obtido: " + match_ok + " | Confere: " + (match_ok == 1))
}
