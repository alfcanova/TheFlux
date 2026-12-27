#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xAD: i32x4.shr_u
#L Secao W3C 2.0: 5.4.8 SIMD Shift | Assinatura: [v128, i32] -> [v128]
#L Algoritmo Complementar: 4-Lane Murmur/FNV Shift-Xor Hash Mixer (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDADI32X4ShrU) {
      print("=== Opcode 0xFD 0xAD: i32x4.shr_u ===")
      was2V128SetI32(0, 0, -1024)
      was2V128SetI32(0, 1, 256)
      was2V128SetI32(0, 2, 0)
      was2V128SetI32(0, 3, 0)
      was2SimdI32x4ShrU(1, 0, 4)
      mut as int64: esp_dir = 268435392
      mut as int64: obt_dir = was2SimdI32x4ExtractLane(1, 0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      was2SimdI32x4ShrU(2, 1, 2)
      mut as int64: obt_alg = was2SimdI32x4ExtractLane(1, 1) + was2SimdI32x4ExtractLane(2, 1)
      mut as int64: esp_alg = 20
      print("Algoritmo (4-Lane Murmur/FNV Shift-Xor Hash Mixer (Hash)) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
