#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x58: v128.store8_lane
#L Secao W3C 2.0: 5.4.8 SIMD MemLane | Assinatura: [i32, v128, lane] -> []
#L Algoritmo Complementar: Sparse Lane Scatter Byte Flush (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD58V128Store8Lane) {
      print("=== Opcode 0xFD 0x58: v128.store8_lane ===")
      was2V128SetI8(0, 0, 10)
      was2V128SetI8(0, 1, 20)
      was2V128SetI8(0, 2, 30)
      was2V128SetI8(0, 3, 77)
      was2V128SetI8(0, 4, 0)
      was2V128SetI8(0, 5, 0)
      was2V128SetI8(0, 6, 0)
      was2V128SetI8(0, 7, 0)
      was2V128SetI8(0, 8, 0)
      was2V128SetI8(0, 9, 0)
      was2V128SetI8(0, 10, 0)
      was2V128SetI8(0, 11, 0)
      was2V128SetI8(0, 12, 0)
      was2V128SetI8(0, 13, 0)
      was2V128SetI8(0, 14, 0)
      was2V128SetI8(0, 15, 0)
      was2SimdV128Store8Lane(80, 0, 3)
      mut as int64: esp_dir = 77
      mut as int64: obt_dir = was2BulkMemRead8(80)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdV128Store8Lane(96, 0, 3)
      mut as int64: match_ok = 0; route { was2BulkMemRead8(80) == was2BulkMemRead8(96) ==> { match_ok = 1 } _ ==> {} }
      print("Algoritmo (Sparse Lane Scatter Byte Flush (Hash)) | Esperado: 1 | Obtido: " + match_ok + " | Confere: " + (match_ok == 1))
}
