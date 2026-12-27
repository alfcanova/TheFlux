#L ==============================================================================
#L WebAssembly 2.0 Showcase 02: Permutacoes SIMD, Dot Product, Q15 DSP e Bitselect
#L Opcodes 0xFD exercitados:
#L   i8x16.shuffle (16 lane immediates), i8x16.swizzle (zeroing >= 16),
#L   v128.bitselect, i32x4.dot_i16x8_s, i16x8.q15mulr_sat_s
#L ==============================================================================

use Was2Intrinsics

program (Wasm20SimdShuffleDotQ15) {
      print("=== WebAssembly 2.0: 02 SIMD Shuffle, Swizzle, Q15 & Dot ===")

      #L 1. i8x16.shuffle intercalando lanes dos dois vetores [b0, c0, b1, c1]
      mut as int64: shuf = was2SimdShuffleInterleave(17, 34, 51, 68)
      print("i8x16.shuffle([0x11,0x22],[0x33,0x44]) u32=" + shuf)

      #L 2. i8x16.swizzle dinamico: indice < 16 seleciona lane, indice >= 16 produz 0!
      mut as int64: swz_swap = was2SimdSwizzlePair(65, 90, 1, 0)
      mut as int64: swz_oob = was2SimdSwizzlePair(65, 90, 0, 19)
      print("i8x16.swizzle([65,90],[1,0])=" + swz_swap + " | oob([0,19])=" + swz_oob)

      #L 3. Selecao bit-a-bit ternaria 128-bit (v128.bitselect)
      mut as int64: bsel = was2SimdBitselectI64(65280, 15, 61680)
      print("v128.bitselect(0xFF00,0x000F,0xF0F0)=" + bsel)

      #L 4. Produto escalar par-a-par i16x8 -> i32x4 (i32x4.dot_i16x8_s)
      mut as int64: dot_i16 = was2SimdI32DotI16x8S(120, -45, 10, 20)
      print("i32x4.dot_i16x8_s([120,-45],[10,20])=" + dot_i16)

      #L 5. Ponto fixo Q15 DSP com arredondamento e saturacao (i16x8.q15mulr_sat_s)
      mut as int64: q15_half = was2SimdI16Q15MulrSatS(16384, 16384)
      mut as int64: q15_sat = was2SimdI16Q15MulrSatS(32768, 32768)
      print("i16x8.q15mulr_sat_s(0.5*0.5)=" + q15_half + " | (-1.0*-1.0 sat)=" + q15_sat)
}
