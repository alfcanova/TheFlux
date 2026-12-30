#L Exemplo Canonico: Integracao Poliglota Real com Python (CPython C-API Embutida)
use LowLevelStdLib as Low

foreign "python" {
      import math

      def poly_py_mul_add(a, b, c):
            return (a * b) + c
}

extern "python" contract (PolyHelperPythonContract) {
      op polyPyMulAdd = "poly_py_mul_add" (as int64: a, as int64: b, as int64: c) as int64
}

program (ExampleOfPolyglotPython) {
      println("==================================================")
      println("  Exemplo: Integracao Poliglota Real (Python)     ")
      println("==================================================")

      unsafe {
            mut as int64: r_ext = polyPyMulAdd(5, 8, 2)
            println("1. foreign Python (5 * 8 + 2): " + r_ext)

            mut as int64: r_inl = inline "python" (as int64: n = 6, as int64: bias = 100) as int64 {
                  total = bias
                  for i in range(1, n + 1):
                        total += i
                  return total
            }
            println("2. inline Python soma 1..6 + 100: " + r_inl)
      }
}
