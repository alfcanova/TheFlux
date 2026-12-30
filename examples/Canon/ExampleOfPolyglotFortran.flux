#L Exemplo Canonico: Integracao Poliglota Real com Fortran (flang / ISO_C_BINDING)
use LowLevelStdLib as Low

program (ExampleOfPolyglotFortran) {
      println("==================================================")
      println("  Exemplo: Integracao Poliglota Real (Fortran)    ")
      println("==================================================")

      unsafe {
            mut as int64: rf = inline "fortran" (as int64: a = 4, as int64: b = 7) as int64 {
                  res = (a * 10) + b
            }
            println("1. inline Fortran ((4 * 10) + 7): " + rf)
      }
}
