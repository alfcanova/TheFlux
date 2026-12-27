#L ==============================================================================
#L WebAssembly 2.0 Showcase 08: Integracao Completa das 6 Vantagens W3C 2.0
#L Une em um unico pipeline deterministico:
#L   1) SIMD 128-bit (dot_i16x8_s + q15mulr_sat_s + f64x2)
#L   2) Bulk Memory + DataCount Sec 12 (memory.init, data.drop, memory.fill, memory.copy)
#L   3) Multi-Value Returns & Multi-Param Loops/Blocks
#L   4) Reference Types (funcref / externref) & Multiple Tables + select tipado
#L   5) Non-Trapping Float-to-Int (trunc_sat)
#L   6) In-Register Sign-Extension (extend8_s / extend16_s)
#L ==============================================================================

use Was2Intrinsics

function (computeSignalScore) (as int64: s0, as int64: s1, as float64: gain) as int64 {
      mut as int64: e0 = was2Extend8S(s0)
      mut as int64: e1 = was2Extend16S(s1)
      mut as int64: dot = was2SimdI32DotI16x8S(e0, e1, 12, -4)
      mut as int64: q15 = was2SimdI16Q15MulrSatS(16384, 8192)
      mut as float64: scaled = (dot + q15) * gain
      mut as int64: sat_score = was2TruncSatF64S(scaled)
      emit(nice, sat_score, "score_ok")
}

program (Wasm20FullIntegration) {
      print("=== WebAssembly 2.0: 08 Full W3C 2.0 Integration ===")

      #L 1. Banner passivo + Bulk Memory
      was2BulkInitPassiveBanner(16)
      was2BulkMemCopy(24, 16, 8)
      mut as int64: hdr_w = was2BulkMemRead8(24)
      mut as int64: hdr_2 = was2BulkMemRead8(29)

      #L 2. DSP SIMD + Sign-Extension + Non-Trapping trunc_sat
      mut as int64: sc = computeSignalScore(250, 65520, 1.5)

      #L 3. Multi-Value DivMod + Multi-Param Loop Fibonacci
      mut as int64: mv_dm = was2MultiValDivModPack(sc, 100)
      mut as int64: fib12 = was2MultiValLoopFib(12)

      #L 4. Multiplas Tabelas (funcref + externref) + select (result externref)
      was2TableExtStoreId(0, 200)
      was2TableExtStoreId(2, 202)
      mut as int64: ext_pick = was2TableExtSelectLoadId(0, 2, 0)
      mut as int64: fn_disp = was2MultiTableInitAndCall(fib12)

      print("banner_bytes=" + hdr_w + ":" + hdr_2 + " | score=" + sc)
      print("mv_divmod=" + mv_dm + " | fib12=" + fib12 + " | ext_pick=" + ext_pick + " | dispatch=" + fn_disp)
}
