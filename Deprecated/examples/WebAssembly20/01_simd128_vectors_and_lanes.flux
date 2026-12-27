#L ==============================================================================
#L WebAssembly 2.0 Showcase 01: SIMD de 128 bits — Vetores, Lanes e Saturacao
#L Compila para opcodes nativos 0xFD em was-2.0 / wat-2.0:
#L   i8x16.splat, i8x16.add_sat_s, i8x16.sub_sat_u, i8x16.avgr_u, i8x16.popcnt,
#L   i8x16.narrow_i16x8_s, i64x2.extmul_low_i32x4_s, f64x2.mul, f64x2.extract_lane
#L ==============================================================================

use Was2Intrinsics

program (Wasm20SimdVectorsAndLanes) {
      print("=== WebAssembly 2.0: 01 SIMD 128-bit Vectors & Lanes ===")

      #L 1. Aritmetica inteira saturada 8-bit (i8x16.add_sat_s / i8x16.sub_sat_u)
      mut as int64: sat_pos = was2SimdI8AddSatS(100, 50)
      mut as int64: sat_neg = was2SimdI8AddSatS(156, 176)
      mut as int64: sub_u0 = was2SimdI8SubSatU(30, 90)
      mut as int64: sub_u1 = was2SimdI8SubSatU(200, 55)
      print("i8x16.add_sat_s(100,50)=" + sat_pos + " | (-100,-80)=" + sat_neg)
      print("i8x16.sub_sat_u(30,90)=" + sub_u0 + " | (200,55)=" + sub_u1)

      #L 2. Media arredondada unsigned (i8x16.avgr_u) e contagem de bits por lane (i8x16.popcnt)
      mut as int64: avg = was2SimdI8AvgrU(10, 21)
      mut as int64: pop = was2SimdI8Popcnt(181)
      print("i8x16.avgr_u(10,21)=" + avg + " | i8x16.popcnt(0xB5)=" + pop)

      #L 3. Estreitamento saturado i16x8 -> i8x16 (i8x16.narrow_i16x8_s)
      mut as int64: nar = was2SimdNarrowI16S(300, -200)
      print("i8x16.narrow_i16x8_s(300,-200) packed_u16=" + nar)

      #L 4. Multiplicacao estendida 32->64 bits (i64x2.extmul_low_i32x4_s)
      mut as int64: extm = was2SimdExtmulLowI32S(100000, -300000)
      print("i64x2.extmul_low_i32x4_s(100000,-300000)=" + extm)

      #L 5. Produto escalar vetorial IEEE-754 f64x2 (f64x2.replace_lane + f64x2.mul + f64x2.extract_lane)
      mut as float64: dot2 = was2SimdF64x2Dot2(3.5, -2.0, 4.0, 1.25)
      print("f64x2.dot2([3.5,-2.0],[4.0,1.25])=" + dot2)
}
