#L ==============================================================================
#L Exemplo 01: WebAssembly 3.0 Memory64 (Enderecamento Linear de 64 bits)
#L ==============================================================================

use Was3Intrinsics

program (DemoMemory64Arena) {
      mut as int64: p0 = was3Mem64Pages()
      mut as int64: old_p = was3Mem64Grow(4)
      mut as int64: p1 = was3Mem64Pages()

      #L Escreve e le inteiros completos de 64 bits (> 32-bit!) na arena de 64 bits (memory 2)
      mut as int64: addr_hi = 196608
      mut as int64: magic64 = 506097522914230528
      mut as int64: st_ok = was3Mem64StoreI64(addr_hi, magic64)
      mut as int64: loaded = was3Mem64LoadI64(addr_hi)

      print("mem64_pages_init=" + p0)
      print("mem64_pages_grown=" + p1)
      print("mem64_val64=" + loaded)
}
