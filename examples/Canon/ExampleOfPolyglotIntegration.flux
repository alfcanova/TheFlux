#L Exemplo Canonico: Integracao Poliglota Nativa Real (C, C++, Rust, Zig)
use LowLevelStdLib as Low

foreign "c" {
      #include <stdint.h>
      #ifdef _WIN32
      __declspec(dllexport)
      #endif
      int64_t poly_c_mul_add(int64_t a, int64_t b, int64_t c) {
            return (a * b) + c;
      }
}

extern "C" contract (PolyHelperCContract) {
      op polyCMulAdd = "poly_c_mul_add" (as int64: a, as int64: b, as int64: c) as int64
}

program (ExampleOfPolyglotIntegration) {
      println("==================================================")
      println("  Exemplo: Integracao Poliglota Real (C/C++/Rs/Zig)")
      println("==================================================")

      unsafe {
            mut as int64: r_ext = polyCMulAdd(3, 5, 2)
            println("1. foreign C (3*5 + 2): " + r_ext)

            mut as int64: rc = inline "c" (as int64: a = 4, as int64: b = 2) as int64 {
                  return (a * 10) + b;
            }
            println("2. inline C soma ponderada: " + rc)

            mut as int64: rcpp = inline "cpp" (as int64: x = 6) as int64 {
                  return (x * x) + 1;
            }
            println("3. inline C++ (6^2 + 1): " + rcpp)

            mut as int64: rrs = inline "rust" (as int64: n = 5) as int64 {
                  let mut acc: i64 = 0;
                  for i in 1..=n { acc += i; }
                  acc
            }
            println("4. inline Rust soma 1..5: " + rrs)

            mut as int64: rzig = inline "zig" (as int64: a = 10, as int64: b = 22) as int64 {
                  return a + b + 100;
            }
            println("5. inline Zig (10 + 22 + 100): " + rzig)
      }
}
