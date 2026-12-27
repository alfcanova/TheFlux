#L ==============================================================================
#L Canon Example: Line Continuation After Infix, Dataflow & Member Operators
#L ==============================================================================

struct (LcBox) {
   imut: .amount: int64
   mut: .tag: int64
}

function (lcAdd3) (as int64: a, as int64: b, as int64: c) as int64 {
   mut as int64: total =
      a +
      b +
      c
   emit(nice, total, "ok")
}

function (lcDouble) (as int64: x) as int64 {
   emit(nice, x * 2, "ok")
}

program (ExampleOfLineContinuationOperators) {
   mut as int64: arith = 10 +
      20 *
      3 -
      5
   print(arith)

   mut as int64: bits = (1 <<
      4) |
      (3 &
      7) ^
      2
   print(bits)

   mut as bool: logic = (arith ==
      65) and
      (bits >
      0) or
      false
   print(logic)

   mut as int64: acc = 10
   acc =+
      15
   print(acc)

   mut as int64: piped = 5 -->
      lcAdd3(it, 10, 20) -->
      lcDouble(it)
   print(piped)

   mut as int64: checked = 25
   mut as int64: in_rng = 0
   route {
      checked in
         10..30 ==>
         { in_rng = 1 }
      _ ==> { in_rng = 0 }
   }
   print(in_rng)

   mut as LcBox: box = LcBox(.amount: 99, .tag: 1)
   mut as int64: box_val = box.
      amount
   print(box_val)
}
