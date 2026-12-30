#L Exemplo Canonico: LowLevelTlsContract (Thread-Local Storage Real)
use LowLevelStdLib as Low

program (ExampleOfUseLowLevelStdLib_LowLevelTlsContract) {
      println("==================================================")
      println("  Exemplo: LowLevelTlsContract                    ")
      println("==================================================")

      unsafe {
            mut as int64: v0 = lowTlsSetI64(1, 4242)
            mut as int64: v1 = lowTlsSetI64(2, 99)
            println("1. TLS escalar slot 1: " + lowTlsGetI64(1))
            println("2. TLS escalar slot 2: " + lowTlsGetI64(2))

            mut as rawptr: tbuf = lowTlsBufferPtr(3, 64)
            mut as bool: tbuf_ok = not lowRawIsNull(tbuf)
            mut as bool: w1 = lowRawStoreI64(tbuf, 123456789)
            println("3. TLS buffer ok/val: " + tbuf_ok + " / " + lowRawLoadI64(tbuf))
      }
}
