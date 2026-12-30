#L Exemplo Canonico: Integracao Poliglota Pascal (Free Pascal Compiler - fpc)
use LowLevelStdLib as Low

program (ExampleOfPolyglotPascal) {
      println("==================================================")
      println("  Exemplo: Integracao Poliglota Pascal (fpc)      ")
      println("==================================================")

      unsafe {
            mut as int64: rp = inline "pascal" (as int64: x = 5, as int64: y = 8) as int64 {
                  Result := (x * 10) + y;
            }
            println("1. inline Pascal ((5 * 10) + 8): " + rp)
      }
}
