#L Exemplo Canonico: Integracao Poliglota Real com NASM (Netwide Assembler x86_64)
use LowLevelStdLib as Low

foreign "nasm" {
      default rel
      %ifidn __OUTPUT_FORMAT__, win64
            %define N_ARG1 rcx
            %define N_ARG2 rdx
            %define N_ARG3 r8
      %else
            %define N_ARG1 rdi
            %define N_ARG2 rsi
            %define N_ARG3 rdx
      %endif
      section .text
      global poly_nasm_mul_add
      poly_nasm_mul_add:
            mov rax, N_ARG1
            imul rax, N_ARG2
            add rax, N_ARG3
            ret
}

extern "nasm" contract (PolyHelperNasmContract) {
      op polyNasmMulAdd = "poly_nasm_mul_add" (as int64: a, as int64: b, as int64: c) as int64
}

program (ExampleOfPolyglotNasm) {
      println("==================================================")
      println("  Exemplo: Integracao Poliglota Real (NASM)       ")
      println("==================================================")

      unsafe {
            mut as int64: r_ext = polyNasmMulAdd(4, 9, 6)
            println("1. foreign NASM (4 * 9 + 6): " + r_ext)

            mut as int64: r_inl = inline "nasm" (as int64: a = 7, as int64: b = 3) as int64 {
                  mov rax, arg1
                  imul rax, 10
                  add rax, arg2
            }
            println("2. inline NASM (7 * 10 + 3): " + r_inl)
      }
}
