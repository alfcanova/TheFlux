#L ==============================================================================
#L WebAssembly 1.0 Showcase 03: Memoria Linear Unica 32-bit e Segmentos Ativos
#L Cobre Cap. 2.4.3, 4.4.7 & 5.5.14 (load8/16/32/64_s/u, store8/16/32/64,
#L acessos desalinhados, memory.size, memory.grow e active data segment)
#L ==============================================================================

use Was1Intrinsics

program (Wasm10LinearMemory32) {
      print("=== [Wasm 1.0 #03] Single 32-bit Linear Memory & Active Data ===")
      was1MemStore8(0, 250)
      print("load8_u(0) = " + was1MemLoad8U(0) + ", load8_s(0) = " + was1MemLoad8S(0))

      was1MemStore16(3, 65000)
      print("unaligned load16_u(3) = " + was1MemLoad16U(3) + ", load16_s(3) = " + was1MemLoad16S(3))

      was1MemStore32(7, 3735928559)
      print("unaligned load32_u(7) = " + was1MemLoad32U(7) + ", load32_s(7) = " + was1MemLoad32S(7))

      was1MemStore64(13, 123456789012345)
      print("unaligned load64(13) = " + was1MemLoad64(13))

      mut as int64: p0 = was1MemPages()
      mut as int64: old_p = was1MemGrowPages(2)
      mut as int64: p1 = was1MemPages()
      print("memory.grow(+2) delta = " + (p1 - p0) + " (old_ok=" + (old_p == p0) + ")")

      mut as int64: b0 = was1ReadActiveBannerByte(0)
      mut as int64: b5 = was1ReadActiveBannerByte(5)
      mut as int64: b7 = was1ReadActiveBannerByte(7)
      print("active data banner bytes [0,5,7] ('W','1','0') = " + b0 + "," + b5 + "," + b7)
}
