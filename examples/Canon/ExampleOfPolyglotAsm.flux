#L Exemplo Canonico: Assembly Inline Nativo Real (--target llvm, x86_64)
use LowLevelStdLib as Low

program (ExampleOfPolyglotAsm) {
      println("==================================================")
      println("  Exemplo: inline \"asm\" Nativo Real (LLVM IR)     ")
      println("==================================================")

      unsafe {
            mut as int64: a = 10
            mut as int64: b = 32
            mut as int64: sum_asm = inline "asm" ( "lea ($1, $2), $0" : "=r" : "r"(a), "r"(b) : "memory" ) as int64
            println("1. inline asm lea (10 + 32): " + sum_asm)
      }
}
