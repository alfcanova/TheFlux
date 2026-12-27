#L ==============================================================================
#L Exemplo 08: Showcase Integrado WebAssembly 3.0 (Memory64 + Multi-Memory + GC +
#L             Tail Calls + Typed Funcrefs + Exception Handling + Relaxed SIMD)
#L ==============================================================================

use Was3Intrinsics

function (accTail) (as int64: n, as int64: acc) as int64 {
      route {
            n <= 0 ==> { emit(nice, acc, "ok") }
            _ ==> { emit(nice, accTail(n - 1, acc + n), "ok") }
      }
}

function (scale2) (as int64: x) as int64 {
      emit(nice, x * 2, "ok")
}

function (was3CallRef1) (as string: fn_name, as int64: v) as int64 {
      route {
            fn_name == "scale2" ==> { emit(nice, scale2(v), "ok") }
            _ ==> { emit(nice, v, "ok") }
      }
}

function (checkedStep) (as int64: v) as int64 {
      route {
            v < 0 ==> { emit(fail, 0, "neg_input") }
            _ ==> { emit(nice, v + 10, "step_ok") }
      }
}

program (DemoWatWasRoundtripSelfHosted) {
      #L 1. Memory64 + Multi-Memory
      mut as int64: old_p = was3Mem64Grow(2)
      mut as int64: cp_ok = was3MultiMemCopy1To2(8192, 64, 8)
      mut as int64: sig64 = was3Mem64LoadI64(8192)
      mut as int64: st_ok = was3Mem64StoreI64(131072, 9007199254740993)
      mut as int64: hi64 = was3Mem64LoadI64(131072)

      #L 2. Wasm GC (Array + Map + i31ref)
      mut as map: meta = map{}
      meta["spec"] = "W3C-Wasm-3.0"
      mut as list of data: seq = [100, 200, 300]

      #L 3. Tail Calls + Typed Function References + Exception Handling + Relaxed SIMD
      mut as int64: tsum = accTail(5000, 0)
      mut as int64: dval = was3CallRef1("scale2", 21)
      mut as data: r_err = checkedStep(-1)
      mut as data: r_ok = checkedStep(32)
      mut as float64: fma = was3SimdDot2Fma(1.5, 2.5, 4.0, 2.0, 0.5, 0.5)

      print("suite=" + meta["spec"])
      print("mem64_hi=" + hi64 + ",rodata_sig=" + sig64)
      print("gc_seq3=" + seq[3] + ",tail5000=" + tsum + ",funcref=" + dval)
      print("exn=" + r_err.sta + "/" + r_ok.val + ",simd=" + fma)
}
