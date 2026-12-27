#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0x0B: v128.store
#L Secao W3C 2.0: 5.4.8 SIMD Mem | Assinatura: [i32, v128] -> []
#L Algoritmo Complementar: 128-bit Vector Serialization to Hash Bucket Arena
#L ==============================================================================

use Was2Intrinsics

program (Op0xFD0BV128Store) {
      print("=== Opcode 0xFD 0x0B: v128.store ===")
      was2V128SetI32(0, 0, 111)
      was2V128SetI32(0, 1, 222)
      was2V128SetI32(0, 2, 333)
      was2V128SetI32(0, 3, 444)
      was2SimdV128Store(64, 0)
      was2SimdV128Load(1, 64)
      mut as int64: esp_dir = 333
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(1, 2)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2BulkMemRead8(64) + was2SimdI32x4ExtractLane(1, 3)
      print("Algoritmo (SoA 128-bit Store + Roundtrip) | Esperado: 555 | Obtido: " + obt_alg + " | Confere: " + (obt_alg == 555))
}
