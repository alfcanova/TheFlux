#L ==============================================================================
#L TheFlux Backend Driver: WAS 3.0 (WebAssembly 3.0 W3C Binary + Was3Vm Runner)
#L Arquivo: flux_was-3.0.flux
#L ==============================================================================

use RuntimeStdLib
use OsStdLib
use IoStdLib

program (FluxWas30) {
      mut as list of data: args = stdRuntimeGetArgs()
      mut as int64: n_args = stdCollectionLength(args)

      mut as string: fluxc_bin = ".\\bin\\fluxc.exe"
      route {
            stdIoFileExists(".\\bin\\fluxc.exe") ==> { fluxc_bin = ".\\bin\\fluxc.exe" }
            stdIoFileExists("bin\\fluxc.exe")    ==> { fluxc_bin = "bin\\fluxc.exe" }
            stdIoFileExists("fluxc.exe")        ==> { fluxc_bin = "fluxc.exe" }
            _                                    ==> { fluxc_bin = "fluxc" }
      }

      mut as int64: user_args_count = 0
      mut as string: first_file = ""
      mut as bool: has_output_flag = false
      mut as string: custom_output = ""
      mut as string: extra_args = ""

      mut as int64: i = 1
      infinite {
            route {
                  i > n_args ==> { break }
                  _ ==> {
                        mut as string: a = "" + args[i]
                        mut as bool: is_self = (a == "flux_was-3.0.flux" or a == ".\\flux_was-3.0.flux" or a == "./flux_was-3.0.flux" or a == "flux_was-3.0.exe" or a == ".\\flux_was-3.0.exe" or a == "bin\\flux_was-3.0.exe" or a == ".\\bin\\flux_was-3.0.exe" or a == "--")
                        route {
                              is_self ==> {}
                              _ ==> {
                                    user_args_count = user_args_count + 1
                                    route {
                                          a == "--no-run" or a == "--inspect" or a == "--no-wasm-names" ==> {
                                                extra_args = extra_args + " \"" + a + "\""
                                          }
                                          a == "-o" or a == "--output" ==> {
                                                has_output_flag = true
                                                extra_args = extra_args + " \"" + a + "\""
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> {
                                                            custom_output = "" + args[i]
                                                            extra_args = extra_args + " \"" + custom_output + "\""
                                                            user_args_count = user_args_count + 1
                                                      }
                                                      _ ==> {}
                                                }
                                          }
                                          a == "--was-profile" or a == "--wasm-profile" ==> {
                                                extra_args = extra_args + " \"" + a + "\""
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> {
                                                            extra_args = extra_args + " \"" + ("" + args[i]) + "\""
                                                            user_args_count = user_args_count + 1
                                                      }
                                                      _ ==> {}
                                                }
                                          }
                                          _ ==> {
                                                mut as bool: is_opt = (a == "--target" or a == "-v" or a == "--version" or a == "--emit-ast" or a == "--emit-fmir" or a == "--emit-llvm" or a == "--emit-wat")
                                                route {
                                                      not is_opt and first_file == "" and stdCollectionLength(a) > 0 and a[1] != "-" ==> {
                                                            first_file = a
                                                      }
                                                      _ ==> {}
                                                }
                                                extra_args = extra_args + " \"" + a + "\""
                                          }
                                    }
                              }
                        }
                        i = i + 1
                  }
            }
      }

      route {
            user_args_count == 0 ==> {
                  println("TheFlux Backend Driver: WAS 3.0 (Compilador WebAssembly 3.0 Binary + Was3Vm)")
                  println("Uso: flux_was-3.0 <arquivo.flux> [--was-profile full|deterministic] [--inspect] [opcoes]")
                  stdOsExit(1)
            }
            _ ==> {}
      }

      route {
            first_file != "" and not stdIoFileExists(first_file) ==> {
                  println("Erro: Arquivo nao encontrado: " + first_file)
                  stdOsExit(1)
            }
            _ ==> {}
      }

      mut as string: stem = ""
      route {
            first_file != "" ==> {
                  mut as int64: flen = stdCollectionLength(first_file)
                  mut as int64: last_slash = 0
                  mut as int64: k = 1
                  infinite {
                        route {
                              k > flen ==> { break }
                              _ ==> {
                                    mut as string: ch = first_file[k]
                                    route { ch == "\\" or ch == "/" ==> { last_slash = k } _ ==> {} }
                                    k = k + 1
                              }
                        }
                  }
                  mut as string: base = first_file
                  route { last_slash > 0 and last_slash < flen ==> { base = first_file[(last_slash + 1)..flen] } _ ==> {} }
                  mut as int64: blen = stdCollectionLength(base)
                  stem = base
                  route { blen > 5 and base[(blen - 4)..blen] == ".flux" ==> { stem = base[1..(blen - 5)] } _ ==> {} }
            }
            _ ==> {}
      }

      mut as string: cmd = fluxc_bin + " --target was-3.0"
      route {
            not has_output_flag and stem != "" ==> {
                  stdOsExec("cmd /c if not exist t_was mkdir t_was")
                  cmd = cmd + " -o \"t_was\\" + stem + "\""
            }
            _ ==> {}
      }
      cmd = cmd + extra_args
      mut as int64: rc = stdOsExec(cmd)
      stdOsExit(rc)
}
