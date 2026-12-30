#L Exemplo Canonico: LowLevelRawMemContract (rawptr, Alocacao Nao-Gerenciada e Typed Load/Store)
use LowLevelStdLib as Low

program (ExampleOfUseLowLevelStdLib_LowLevelRawMemContract) {
      println("==================================================")
      println("  Exemplo: LowLevelRawMemContract (rawptr real)   ")
      println("==================================================")

      unsafe {
            mut as rawptr: nilp = lowRawNull()
            println("1. Ponteiro nulo ok: " + lowRawIsNull(nilp))

            mut as rawptr: p = lowRawAllocAligned(64, 16)
            println("2. Alocado alinhado valido: " + (not lowRawIsNull(p)))

            mut as rawptr: p2 = lowRawAdd(p, 8)
            println("3. Aritmetica rawptr (diff): " + lowRawDiff(p2, p))

            mut as bool: s1 = lowRawStoreU8(p, 255)
            mut as bool: s2 = lowRawStoreI32(lowRawAdd(p, 8), -123456)
            mut as bool: s3 = lowRawStoreI64(lowRawAdd(p, 16), 9876543210123)
            mut as bool: s4 = lowRawStoreF64(lowRawAdd(p, 24), 3.25)

            println("4. Load U8: " + lowRawLoadU8(p))
            println("   Load I32: " + lowRawLoadI32(lowRawAdd(p, 8)))
            println("   Load I64: " + lowRawLoadI64(lowRawAdd(p, 16)))
            println("   Load F64: " + lowRawLoadF64(lowRawAdd(p, 24)))

            mut as rawptr: q = lowRawAllocZeroed(32)
            mut as int64: mc = lowRawMemcpy(q, p, 32)
            mut as int64: cmp_eq = lowRawMemcmp(p, q, 32)
            println("5. Memcpy/Memcmp igual: " + cmp_eq)

            mut as rawptr: cstr = lowRawAllocCstr("TheFlux-RawPtr")
            println("6. Cstr roundtrip: " + lowRawReadCstr(cstr))

            mut as bool: f1 = lowRawFree(cstr)
            mut as bool: f2 = lowRawFree(q)
            mut as bool: f3 = lowRawFree(p)
            println("7. Liberacao: " + (f1 and f2 and f3))
      }
}
