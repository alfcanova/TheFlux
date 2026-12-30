#L Exemplo Canonico: LowLevelAtomicsContract (Operacoes Atomicas Reais Lock-Free)
use LowLevelStdLib as Low

program (ExampleOfUseLowLevelStdLib_LowLevelAtomicsContract) {
      println("==================================================")
      println("  Exemplo: LowLevelAtomicsContract                ")
      println("==================================================")

      unsafe {
            mut as rawptr: buf = lowRawAllocZeroed(16)
            mut as bool: s64 = lowAtomicStoreI64(buf, 100)
            println("1. LoadI64 inicial: " + lowAtomicLoadI64(buf))

            mut as int64: prev_add = lowAtomicFetchAddI64(buf, 25)
            println("2. FetchAdd(25) prev/atual: " + prev_add + " -> " + lowAtomicLoadI64(buf))

            mut as int64: prev_sub = lowAtomicFetchSubI64(buf, 5)
            println("3. FetchSub(5) prev/atual: " + prev_sub + " -> " + lowAtomicLoadI64(buf))

            mut as bool: cas_fail = lowAtomicCasI64(buf, 999, 777)
            mut as bool: cas_ok = lowAtomicCasI64(buf, 120, 500)
            println("4. CAS fail/ok: " + cas_fail + "/" + cas_ok + " -> " + lowAtomicLoadI64(buf))

            mut as int64: prev_xchg = lowAtomicXchgI64(buf, 888)
            println("5. Xchg(888) prev/atual: " + prev_xchg + " -> " + lowAtomicLoadI64(buf))

            mut as rawptr: p32 = lowRawAdd(buf, 8)
            mut as bool: s32 = lowAtomicStoreI32(p32, 10)
            mut as int64: a32 = lowAtomicFetchAddI32(p32, 32)
            mut as bool: fn_ok = lowAtomicFenceSeqCst()
            println("6. Atomics I32 + Fence: " + a32 + " -> " + lowAtomicLoadI32(p32) + " (" + fn_ok + ")")

            mut as bool: freed = lowRawFree(buf)
      }
}
