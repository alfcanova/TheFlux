#L ==============================================================================
#L Canon Example: Line Continuation Inside () and [] Delimiters
#L ==============================================================================

function (lcSumWeighted) (
   as int64: a,
   as int64: b,
   as int64: c,
   as int64: w
) as int64 {
   emit(nice, (
      a +
      b +
      c
   ) * w, "ok")
}

program (ExampleOfLineContinuationDelimiters) {
   mut as int64: res = lcSumWeighted(
      10,
      20,
      30,
      2
   )
   print(res)

   mut as list of int64: xs = [
      1,
      2,
      3,
      4,
      5
   ]
   print(stdCollectionLength(xs))
   print(xs[
      3
   ])

   mut as bool: cond = (
      res == 120 and
      xs[1] == 1 and
      xs[5] == 5
   )
   print(cond)
}
