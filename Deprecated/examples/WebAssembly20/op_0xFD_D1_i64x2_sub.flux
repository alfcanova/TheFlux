#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFD 0xD1: i64x2.sub
#L Secao W3C 2.0: 5.4.8 SIMD Binary | Assinatura: [v128, v128] -> [v128]
#L Algoritmo Complementar: Dual-Stream 64-bit Prefix Accumulator
#L ==============================================================================

use Was2Intrinsics

program (Op0xFDD1I64X2Sub) {
      print("=== Opcode 0xFD 0xD1: i64x2.sub ===")
      was2V128SetI64(0, 0, -100)
      was2V128SetI64(0, 1, 500000)
      was2V128SetI64(1, 0, 200)
      was2V128SetI64(1, 1, 500000)
      was2SimdI64x2Sub(2, 0, 1)
      mut as int64: esp_dir = 0
      mut as int64: obt_dir = was2SimdI64x2ExtractLane(2, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: obt_alg = was2SimdI64x2ExtractLane(2, 0) + was2SimdI64x2ExtractLane(2, 1)
      mut as int64: esp_alg = -300
      print("Algoritmo (Dual-Stream 64-bit Prefix Accumulator) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
