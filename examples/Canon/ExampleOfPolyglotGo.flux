#L Exemplo Canonico: Integracao Poliglota Real com Go (CGO / buildmode c-shared & c-archive)
use LowLevelStdLib as Low

foreign "go" {
      package main
      import "C"
      //export poly_go_mul_add
      func poly_go_mul_add(a int64, b int64, c int64) int64 {
            return (a * b) + c
      }
      func main() {}
}

extern "go" contract (PolyHelperGoContract) {
      op polyGoMulAdd = "poly_go_mul_add" (as int64: a, as int64: b, as int64: c) as int64
}

program (ExampleOfPolyglotGo) {
      println("==================================================")
      println("  Exemplo: Integracao Poliglota Real (Go)         ")
      println("==================================================")

      unsafe {
            mut as int64: r_ext = polyGoMulAdd(6, 7, 10)
            println("1. foreign Go (6 * 7 + 10): " + r_ext)

            mut as int64: r_inl = inline "go" (as int64: n = 5, as int64: bias = 100) as int64 {
                  var acc int64 = bias
                  for i := int64(1); i <= n; i++ {
                        acc += i
                  }
                  return acc
            }
            println("2. inline Go soma 1..5 + 100: " + r_inl)
      }
}
