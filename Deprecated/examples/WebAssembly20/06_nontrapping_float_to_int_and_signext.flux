#L ==============================================================================
#L WebAssembly 2.0 Showcase 06: Conversoes Float->Int Sem Trap & Sign-Extension
#L Opcodes W3C 2.0:
#L   0xFC 0..7: i64.trunc_sat_f64_s, i32.trunc_sat_f64_u (saturacao em NaN / +-Inf / overflow)
#L   0xC0..0xC4: i64.extend8_s, i64.extend16_s, i64.extend32_s
#L ==============================================================================

use Was2Intrinsics

program (Wasm20TruncSatAndSignExt) {
      print("=== WebAssembly 2.0: 06 Non-Trapping trunc_sat & Sign-Ext ===")

      #L 1. NaN (0.0 /f 0.0) converte para 0 sem disparar trap!
      mut as float64: z = 0.0
      mut as float64: nan_v = z /f z
      mut as int64: s_nan = was2TruncSatF64S(nan_v)
      mut as int64: s_pos = was2TruncSatF64S(1.0e30)
      mut as int64: s_neg = was2TruncSatF64S(-1.0e30)
      mut as int64: s_val = was2TruncSatF64S(-42.9)
      print("i64.trunc_sat_f64_s: NaN=" + s_nan + " | +1e30=" + s_pos + " | -1e30=" + s_neg + " | -42.9=" + s_val)

      #L 2. Unsigned 32-bit saturating conversion (i32.trunc_sat_f64_u)
      mut as int64: u_neg = was2TruncSatI32F64U(-15.5)
      mut as int64: u_nan = was2TruncSatI32F64U(nan_v)
      mut as int64: u_big = was2TruncSatI32F64U(9.0e15)
      mut as int64: u_ok = was2TruncSatI32F64U(250.75)
      print("i32.trunc_sat_f64_u: -15.5=" + u_neg + " | NaN=" + u_nan + " | +9e15=" + u_big + " | 250.75=" + u_ok)

      #L 3. Extensao de sinal intra-registrador (extend8_s, extend16_s, extend32_s)
      mut as int64: e8_neg = was2Extend8S(254)
      mut as int64: e8_pos = was2Extend8S(127)
      mut as int64: e16_neg = was2Extend16S(65500)
      mut as int64: e32_neg = was2Extend32S(4294967200)
      print("sign_ext: ext8(0xFE)=" + e8_neg + " | ext8(0x7F)=" + e8_pos + " | ext16(65500)=" + e16_neg + " | ext32(4294967200)=" + e32_neg)
}
