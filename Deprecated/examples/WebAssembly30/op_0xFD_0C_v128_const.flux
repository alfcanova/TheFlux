#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x0C: v128.const
#L Secao W3C 2.0: 5.4.8 SIMD Const | Assinatura: [] -> [v128]
#L Algoritmo Complementar: Constant S-Box Permutation Mask (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD0CV128Const) {
      print("=== Opcode 0xFD 0x0C: v128.const ===")
      was2SimdV128Const(0, "0102030405060708090a0b0c0d0e0f10")
      mut as int64: esp_dir = 16
      mut as int64: obt_dir = was2SimdI8x16ExtractLaneU(0, 15)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: s = 0; mut as int64: k = 0; infinite { route { k >= 16 ==> { break } _ ==> { s = s + was2V128GetU8(0, k); k = k + 1 } } }
      print("Algoritmo (16-Byte LUT Hash Sum) | Esperado: 136 | Obtido: " + s + " | Confere: " + (s == 136))
}
