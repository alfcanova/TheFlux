#L ==============================================================================
#L Exemplo 06: WebAssembly 3.0 Exception Handling (Section 13 Tag + try_table)
#L ==============================================================================

function (safeDivide) (as int64: a, as int64: b) as int64 {
      mut as int64: q = (a /i b) ? {
            ==> emit(fail, 0, "div_by_zero")
            ==> emit(nice, q, "div_ok")
      }
}

program (DemoExceptionHandlingTryTable) {
      mut as int64: bad = safeDivide(42, 0)
      print("exn_bad=" + bad.sta + ":" + bad.msg)

      mut as int64: good = safeDivide(42, 6)
      print("exn_good=" + good.sta + ":" + good.val + ":" + good.msg)
}
