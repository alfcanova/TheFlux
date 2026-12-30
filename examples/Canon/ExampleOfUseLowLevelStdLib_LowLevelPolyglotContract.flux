#L Exemplo de Uso: LowLevelPolyglotContract (Toolchains e Carga Dinamica Compartilhada Real)
use LowLevelStdLib as Low

program (ExampleOfUseLowLevelStdLib_LowLevelPolyglotContract) {
      println("==================================================")
      println("  Exemplo: LowLevelPolyglotContract               ")
      println("==================================================")

      mut as list of string: langs = lowPolySupportedLanguages()
      println("1. Linguagens suportadas (qtd >= 7): " + (stdCollectionLength(langs) >= 7))
      println("2. Toolchain desconhecida disponivel: " + lowPolyHasToolchain("unknown_lang_m2"))

      unsafe {
            mut as string: os_name = lowCpuTargetOs()
            mut as string: lib_name = "libc.so.6"
            mut as string: sym_name = "getpid"
            route {
                  os_name == "windows" ==> {
                        lib_name = "kernel32.dll"
                        sym_name = "GetCurrentProcessId"
                  }
                  _ ==> {}
            }

            mut as int64: h = lowPolyOpenSharedLib(lib_name)
            println("3. Handle biblioteca do SO valido: " + (h != 0))

            mut as rawptr: sym = lowPolyResolveSymbol(h, sym_name)
            println("4. Simbolo resolvido nao-nulo: " + (not lowRawIsNull(sym)))

            mut as bool: closed = lowPolyCloseSharedLib(h)
            println("5. Biblioteca fechada com exito: " + closed)

            mut as int64: h_bad = lowPolyOpenSharedLib("__theflux_nonexistent_lib_m2__.so")
            mut as string: err_msg = lowPolyLastError()
            println("6. Falha controlada para lib inexistente: " + (h_bad == 0 and stdCollectionLength(err_msg) > 0))
      }
}
