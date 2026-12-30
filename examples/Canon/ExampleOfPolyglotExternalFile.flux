#L Exemplo Canonico: Unidade Estrangeira em Arquivo Externo (extern "c" file)
use LowLevelStdLib as Low

extern "c" file "examples/Canon/poly_external_helper.c" contract (PolyExternalCHelperContract) {
      op polyExtCubePlus = "poly_ext_cube_plus" (as int64: x, as int64: bias) as int64
}

program (ExampleOfPolyglotExternalFile) {
      println("==================================================")
      println("  Exemplo: Unidade Poliglota em Arquivo Externo   ")
      println("==================================================")

      unsafe {
            mut as int64: r = polyExtCubePlus(3, 15)
            println("1. extern c file poly_ext_cube_plus(3, 15): " + r)
      }
}
