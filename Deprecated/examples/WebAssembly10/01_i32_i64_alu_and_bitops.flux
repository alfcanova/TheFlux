#L ==============================================================================
#L WebAssembly 1.0 Showcase 01: ALU Inteira 32/64-bit e Operacoes de Bits
#L Cobre Cap. 4.3.2 (clz, ctz, popcnt, rotl, rotr, div_u/rem_u, shifts mod 32/64 e lt_u)
#L ==============================================================================

use Was1Intrinsics

program (Wasm10AluAndBitops) {
      print("=== [Wasm 1.0 #01] i32 / i64 ALU & Bitwise Intrinsics ===")
      print("i32.clz(0x000F0000) = " + was1I32Clz(983040))
      print("i32.ctz(0x000F0000) = " + was1I32Ctz(983040))
      print("i32.popcnt(0xF0F0A5A5) = " + was1I32Popcnt(4042302885))
      print("i32.rotl(0x12345678, 8) = " + was1I32Rotl(305419896, 8))
      print("i32.rotr(0x12345678, 8) = " + was1I32Rotr(305419896, 8))
      print("i32.div_u(4000000000, 1000) = " + was1I32DivU(4000000000, 1000))
      print("i32.rem_u(4000000007, 1000) = " + was1I32RemU(4000000007, 1000))

      mut as int64: big = (1 << 48) | (7 << 12)
      print("i64.clz(big) = " + was1I64Clz(big))
      print("i64.ctz(big) = " + was1I64Ctz(big))
      print("i64.popcnt(big) = " + was1I64Popcnt(big))
      print("i64.rotl(0x0102030405060708, 16) = " + was1I64Rotl(72623859790382856, 16))
      print("i64.rotr(0x0102030405060708, 16) = " + was1I64Rotr(72623859790382856, 16))

      mut as int64: high_u64 = (-100)
      print("i64.div_u(u64_max-99, 10) = " + was1I64DivU(high_u64, 10))
      print("i64.rem_u(u64_max-99, 10) = " + was1I64RemU(high_u64, 10))
      print("i64.lt_u(42, u64_max-99) = " + was1I64LtU(42, high_u64))
}
