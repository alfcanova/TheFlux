#L ==============================================================================
#L WebAssembly 1.0 Showcase 02: IEEE 754-2019 f32 / f64 e Conversoes Numericas
#L Cobre Cap. 4.3.2 & 4.3.3 (sqrt, ceil, floor, trunc, nearest ties-to-even,
#L min, max, copysign, demote_f64, promote_f32, reinterpret e trunc float->int)
#L ==============================================================================

use Was1Intrinsics

program (Wasm10Ieee754AndConversions) {
      print("=== [Wasm 1.0 #02] IEEE 754-2019 f32/f64 & Conversions ===")
      print("f64.sqrt(2.25) = " + was1F64Sqrt(2.25))
      print("f64.ceil(-3.25) = " + was1F64Ceil(-3.25))
      print("f64.floor(-3.25) = " + was1F64Floor(-3.25))
      print("f64.trunc(-3.75) = " + was1F64Trunc(-3.75))
      print("f64.nearest(2.5) [ties-to-even] = " + was1F64Nearest(2.5))
      print("f64.nearest(3.5) [ties-to-even] = " + was1F64Nearest(3.5))
      print("f64.min(4.5, -2.25) = " + was1F64Min(4.5, -2.25))
      print("f64.max(4.5, -2.25) = " + was1F64Max(4.5, -2.25))
      print("f64.copysign(12.5, -1.0) = " + was1F64Copysign(12.5, -1.0))
      print("f32.demote_promote(1.5) = " + was1F32DemotePromote(1.5))

      mut as int64: bits = was1I64ReinterpretF64(1.0)
      print("i64.reinterpret_f64(1.0) = " + bits)
      print("f64.reinterpret_i64(bits) = " + was1F64ReinterpretI64(bits))
      print("i64.trunc_f64_s(-98765.875) = " + was1I64TruncF64S(-98765.875))
      print("i32.trunc_f64_u(3000000000.75) = " + was1I32TruncF64U(3000000000.75))
}
