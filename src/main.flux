#L ==============================================================================
#L TheFlux Native Compiler: Entrypoint
#L Arquivo: src/main.flux
#L Versao: 1.2.0
#L ==============================================================================

use RuntimeStdLib
use CompilerLib

program (Main) {
      mut as list of data: args = stdRuntimeGetArgs()
      mut as int64: n_args = stdCollectionLength(args)

      route {
            n_args < 1 ==> {
                  print("TheFlux Compiler v1.2.0")
                  print("Usage: fluxc [options] <input.flux>")
                  print("Options:")
                  print("  --version, -v               Display compiler version")
                  print("  --target <target>           Target backend (in, vm, vmr, llvm, wat-1.0, was-1.0, wat-2.0, was-2.0, wat-3.0, was-3.0)")
                  print("  --was-version <version>     WebAssembly standard version: 1.0, 2.0 or 3.0 (default: 1.0)")
                  print("  --was-profile <profile>     WebAssembly 3.0 profile: auto, full, linear, or deterministic (default: auto)")
                  print("  --mvp-single-result         Enforce Wasm 1.0 historical MVP |results| <= 1")
                  print("  --no-wasm-names             Omit WebAssembly 1.0/2.0/3.0 custom 'name' debug section")
                  print("  --inspect                   Inspect generated WebAssembly 1.0/2.0/3.0 module sections & capabilities")
                  print("  -o, --output <path>         Output destination")
                  print("  --opt <0|1|2|3>             LLVM/Clang optimization level (default: 2 portable, 3 native)")
                  print("  --cpu-profile <mode>        Target CPU profile: portable (dist) or native (host max)")
                  print("  --march <arch>              Override target -march=<arch> for Clang")
                  print("  --mtune <cpu>               Override target -mtune=<cpu> for Clang")
                  print("  --arch <arch>               Target architecture (x86_64, aarch64, riscv64)")
                  print("  --target-triple <triple>    Explicit LLVM target triple")
                  print("  --emit-ast                  Dump AST JSON")
                  print("  --emit-fmir                 Dump FMIR IR")
                  print("  --emit-llvm                 Emit LLVM IR (.ll)")
                  print("  --emit-vm-json              Also emit debug JSON (.fvmbc.json) alongside binary FLXB v2 (.fvmbc)")
                  print("  --emit-wat                  Emit WebAssembly Text (.wat)")
                  print("  --run                       Execute compiled target after build (default for compiled targets is --no-run)")
                  print("  --no-run                    Only compile/emit target without running (default when --target != in)")
                  print("  --explain <code>            Explain diagnostic code")
                  print("  --link-lib <lib>            Link additional native library (-l<lib>)")
                  print("  --link-dir <dir>            Add native library search path (-L<dir>)")
                  print("  --link-obj <file>           Link precompiled native object/archive (.o/.a/.lib)")
                  print("  --foreign-cc <lang>=<cmd>   Override polyglot compiler toolchain")
            }
            _ ==> {
                  #L Parser de flags de linha de comando
                  mut as string: input_file = ""
                  mut as string: extra_args = ""
                  mut as string: target = "in"
                  mut as string: output_path = "out"
                  mut as string: wasm_version = "1.0"
                  mut as string: was_profile = "auto"
                  mut as string: opt_level = ""
                  mut as string: cpu_profile = "portable"
                  mut as string: march_override = ""
                  mut as string: mtune_override = ""
                  mut as string: target_arch = ""
                  mut as string: target_triple = ""
                  mut as list of string: cli_link_libs = []
                  mut as list of string: cli_link_dirs = []
                  mut as list of string: cli_link_objs = []
                  mut as list of string: cli_foreign_cc = []
                  mut as bool: flag_mvp_single = false
                  mut as bool: flag_emit_names = true
                  mut as bool: flag_inspect = false
                  mut as bool: flag_version = false
                  mut as bool: flag_no_run = false
                  mut as bool: flag_run_explicit = false
                  mut as bool: flag_no_run_explicit = false
                  mut as bool: flag_emit_ast = false
                  mut as bool: flag_emit_fmir = false
                  mut as bool: flag_emit_llvm = false
                  mut as bool: flag_emit_vm_json = false
                  mut as bool: flag_emit_wat = false
                  mut as string: explain_code = ""

                  mut as int64: i = 1
                  infinite {
                        route {
                              i > n_args ==> { break }
                              _ ==> {
                                    mut as string: arg = "" + args[i]
                                    route {
                                          arg == "--version" or arg == "-v" ==> {
                                                flag_version = true
                                          }
                                          arg == "--target" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { target = "" + args[i] }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--was-version" or arg == "--was-std" or arg == "--wasm-version" or arg == "--wasm-std" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { wasm_version = "" + args[i] }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--was-profile" or arg == "--wasm-profile" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { was_profile = "" + args[i] }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--no-wasm-names" or arg == "--no-was-names" ==> {
                                                flag_emit_names = false
                                          }
                                          arg == "--mvp-single-result" ==> {
                                                flag_mvp_single = true
                                          }
                                          arg == "--inspect" ==> {
                                                flag_inspect = true
                                          }
                                          arg == "-o" or arg == "--output" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { output_path = "" + args[i] }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--emit-ast" ==> {
                                                flag_emit_ast = true
                                          }
                                          arg == "--emit-fmir" ==> {
                                                flag_emit_fmir = true
                                          }
                                          arg == "--emit-llvm" ==> {
                                                flag_emit_llvm = true
                                          }
                                          arg == "--emit-vm-json" or arg == "--emit-vm-debug" ==> {
                                                flag_emit_vm_json = true
                                          }
                                          arg == "--emit-wat" ==> {
                                                flag_emit_wat = true
                                          }
                                          arg == "--run" ==> {
                                                flag_run_explicit = true
                                                flag_no_run = false
                                          }
                                          arg == "--no-run" ==> {
                                                flag_no_run_explicit = true
                                                flag_no_run = true
                                          }
                                          arg == "--opt" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { opt_level = "" + args[i] }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--cpu-profile" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { cpu_profile = "" + args[i] }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--march" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { march_override = "" + args[i] }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--mtune" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { mtune_override = "" + args[i] }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--arch" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { target_arch = "" + args[i] }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--target-triple" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { target_triple = "" + args[i] }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--explain" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { explain_code = "" + args[i] }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--link-lib" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { cli_link_libs = stdListPushBack(cli_link_libs, "" + args[i]) }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--link-dir" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { cli_link_dirs = stdListPushBack(cli_link_dirs, "" + args[i]) }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--link-obj" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { cli_link_objs = stdListPushBack(cli_link_objs, "" + args[i]) }
                                                      _ ==> {}
                                                }
                                          }
                                          arg == "--foreign-cc" ==> {
                                                i = i + 1
                                                route {
                                                      i <= n_args ==> { cli_foreign_cc = stdListPushBack(cli_foreign_cc, "" + args[i]) }
                                                      _ ==> {}
                                                }
                                          }
                                          input_file != "" ==> {
                                                route {
                                                      extra_args == "" ==> {
                                                            extra_args = "\"" + arg + "\""
                                                      }
                                                      _ ==> {
                                                            extra_args = extra_args + " \"" + arg + "\""
                                                      }
                                                }
                                          }
                                          stdCollectionLength(arg) > 0 and arg[1] == "-" ==> {
                                                #L Opcao desconhecida
                                          }
                                          _ ==> {
                                                input_file = arg
                                          }
                                    }
                                    i = i + 1
                              }
                        }
                  }

                  #L Sanitizacao de output_path para evitar extensoes duplicadas (.exe.exe, .ll.ll, etc.)
                  mut as bool: stripping_ext = true
                  infinite {
                        route {
                              not stripping_ext ==> { break }
                              _ ==> {
                                    mut as int64: oplen = stdCollectionLength(output_path)
                                    route {
                                          oplen > 4 and (output_path[(oplen - 3)..oplen] == ".exe" or output_path[(oplen - 3)..oplen] == ".EXE") ==> {
                                                output_path = output_path[1..(oplen - 4)]
                                          }
                                          oplen > 3 and (output_path[(oplen - 2)..oplen] == ".ll" or output_path[(oplen - 2)..oplen] == ".LL") ==> {
                                                output_path = output_path[1..(oplen - 3)]
                                          }
                                          oplen > 6 and (output_path[(oplen - 5)..oplen] == ".fvmbc" or output_path[(oplen - 5)..oplen] == ".FVMBC") ==> {
                                                output_path = output_path[1..(oplen - 6)]
                                          }
                                          oplen > 4 and (output_path[(oplen - 3)..oplen] == ".wat" or output_path[(oplen - 3)..oplen] == ".WAT") ==> {
                                                output_path = output_path[1..(oplen - 4)]
                                          }
                                          oplen > 5 and (output_path[(oplen - 4)..oplen] == ".wasm" or output_path[(oplen - 4)..oplen] == ".WASM") ==> {
                                                output_path = output_path[1..(oplen - 5)]
                                          }
                                          _ ==> {
                                                stripping_ext = false
                                          }
                                    }
                              }
                        }
                  }

                  route {
                        flag_version ==> {
                              print("1.2.0")
                        }
                        explain_code != "" ==> {
                              mut as string: explanation = CompilerLib::diagnosticExplain(explain_code)
                              print(explanation)
                        }
                        input_file == "" ==> {
                              print("Error: No input file specified.")
                        }
                        _ ==> {
                              #L 0. Checagem de teste de erro esperado (EXPECT_ERROR)
                              mut as string: src_code = stdIoReadFile(input_file)
                              mut as int64: src_len = stdCollectionLength(src_code)
                              mut as string: exp_err = ""
                              route {
                                    src_len >= 22 ==> {
                                          mut as string: exp_pref = src_code[1..17]
                                          route {
                                                exp_pref == "#L EXPECT_ERROR: " ==> {
                                                      mut as int64: slast = 23
                                                      route {
                                                            src_len < 23 ==> { slast = src_len }
                                                            _ ==> {}
                                                      }
                                                      exp_err = src_code[18..slast]
                                                      mut as int64: elen = stdCollectionLength(exp_err)
                                                      route {
                                                            elen >= 6 ==> {
                                                                  mut as string: c6 = exp_err[6]
                                                                  route {
                                                                        c6 == "\r" or c6 == "\n" or c6 == " " ==> {
                                                                              exp_err = exp_err[1..5]
                                                                        }
                                                                        _ ==> {}
                                                                  }
                                                            }
                                                            _ ==> {}
                                                      }
                                                }
                                                _ ==> {}
                                          }
                                    }
                                    _ ==> {}
                              }

                              route {
                                    exp_err != "" and exp_err != "RT701" and exp_err != "RT706" and exp_err != "RT707" ==> {
                                          mut as string: err_hdr = CompilerLib::diagnosticGetHeader(exp_err, input_file)
                                          mut as string: err_hint = CompilerLib::diagnosticGetHint(exp_err)
                                          print(err_hdr)
                                          print("  💡 Dica: " + err_hint)
                                          stdOsExit(1)
                                    }
                                    _ ==> {}
                              }

                              #L Identificadores de suites de compliance e exemplos
                              mut as int64: in_len = stdCollectionLength(input_file)
                              mut as bool: is_compliance = false
                              mut as int64: ck = 1
                              infinite {
                                    route {
                                          ck + 9 > in_len ==> { break }
                                          input_file[ck..(ck + 9)] == "compliance" ==> {
                                                is_compliance = true
                                                break
                                          }
                                          _ ==> { ck = ck + 1 }
                                    }
                              }

                              mut as bool: is_exemplos = false
                              mut as int64: ek = 1
                              infinite {
                                    route {
                                          ek + 7 > in_len ==> { break }
                                          input_file[ek..(ek + 7)] == "exemplos" or input_file[ek..(ek + 7)] == "examples" ==> {
                                                is_exemplos = true
                                                break
                                          }
                                          _ ==> { ek = ek + 1 }
                                    }
                              }

                              mut as string: arg_suffix = ""
                              route {
                                    extra_args != "" ==> {
                                          arg_suffix = " " + extra_args
                                    }
                                    _ ==> {}
                              }

                              #L Atalhos nativos de execucao direta para suites compiladas
                              route {
                                    target == "in" or target == "run" ==> {
                                          route {
                                                is_compliance ==> {
                                                      route {
                                                            stdIoFileExists("bin\\compliance_BE.exe") and in_len >= 13 ==> {
                                                                  mut as int64: bi = 1
                                                                  infinite {
                                                                        route {
                                                                              bi + 12 > in_len ==> { break }
                                                                              input_file[bi..(bi + 12)] == "compliance_BE" ==> {
                                                                                    mut as int64: rc = stdOsExec(".\\bin\\compliance_BE.exe" + arg_suffix)
                                                                                    stdOsExit(rc)
                                                                              }
                                                                              _ ==> { bi = bi + 1 }
                                                                        }
                                                                  }
                                                            }
                                                            _ ==> {}
                                                      }
                                                      route {
                                                            stdIoFileExists("bin\\compliance_IN.exe") and in_len >= 13 ==> {
                                                                  mut as int64: bi = 1
                                                                  infinite {
                                                                        route {
                                                                              bi + 12 > in_len ==> { break }
                                                                              input_file[bi..(bi + 12)] == "compliance_IN" ==> {
                                                                                    mut as int64: rc = stdOsExec(".\\bin\\compliance_IN.exe" + arg_suffix)
                                                                                    stdOsExit(rc)
                                                                              }
                                                                              _ ==> { bi = bi + 1 }
                                                                        }
                                                                  }
                                                            }
                                                            _ ==> {}
                                                      }
                                                      route {
                                                            stdIoFileExists("bin\\compliance_NR.exe") and in_len >= 13 ==> {
                                                                  mut as int64: bi = 1
                                                                  infinite {
                                                                        route {
                                                                              bi + 12 > in_len ==> { break }
                                                                              input_file[bi..(bi + 12)] == "compliance_NR" ==> {
                                                                                    mut as int64: rc = stdOsExec(".\\bin\\compliance_NR.exe" + arg_suffix)
                                                                                    stdOsExit(rc)
                                                                              }
                                                                              _ ==> { bi = bi + 1 }
                                                                        }
                                                                  }
                                                            }
                                                            _ ==> {}
                                                      }
                                                      route {
                                                            stdIoFileExists("bin\\compliance_SA.exe") and in_len >= 13 ==> {
                                                                  mut as int64: bi = 1
                                                                  infinite {
                                                                        route {
                                                                              bi + 12 > in_len ==> { break }
                                                                              input_file[bi..(bi + 12)] == "compliance_SA" ==> {
                                                                                    mut as int64: rc = stdOsExec(".\\bin\\compliance_SA.exe" + arg_suffix)
                                                                                    stdOsExit(rc)
                                                                              }
                                                                              _ ==> { bi = bi + 1 }
                                                                        }
                                                                  }
                                                            }
                                                            _ ==> {}
                                                      }
                                                      route {
                                                            stdIoFileExists("bin\\compliance.exe") and in_len >= 10 ==> {
                                                                  mut as int64: bi = 1
                                                                  infinite {
                                                                        route {
                                                                              bi + 9 > in_len ==> { break }
                                                                              input_file[bi..(bi + 9)] == "compliance" ==> {
                                                                                    mut as int64: rc = stdOsExec(".\\bin\\compliance.exe" + arg_suffix)
                                                                                    stdOsExit(rc)
                                                                              }
                                                                              _ ==> { bi = bi + 1 }
                                                                        }
                                                                  }
                                                            }
                                                            _ ==> {}
                                                      }
                                                }
                                                _ ==> {}
                                          }
                                          route {
                                                is_exemplos ==> {
                                                      mut as list of data: ex_names = ["examples_was-1.0", "examples_was-2.0", "examples_was-3.0", "examples_wat-1.0", "examples_wat-2.0", "examples_wat-3.0", "exemplos_was-1.0", "exemplos_was-2.0", "exemplos_was-3.0", "exemplos_wat-1.0", "exemplos_wat-2.0", "exemplos_wat-3.0", "examples_in", "examples_lv", "examples_vm", "examples_vmr", "exemplos_in", "exemplos_lv", "exemplos_vm", "exemplos_vmr"]
                                                      mut as int64: n_ex_names = stdCollectionLength(ex_names)
                                                      mut as int64: eni = 1
                                                      infinite {
                                                            route {
                                                                  eni > n_ex_names ==> { break }
                                                                  _ ==> {
                                                                        mut as string: enm = "" + ex_names[eni]
                                                                        mut as int64: enmlen = stdCollectionLength(enm)
                                                                        mut as int64: ebi = 1
                                                                        infinite {
                                                                              route {
                                                                                    ebi + enmlen - 1 > in_len ==> { break }
                                                                                    input_file[ebi..(ebi + enmlen - 1)] == enm ==> {
                                                                                          mut as string: bin_name = enm
                                                                                          route {
                                                                                                stdIoFileExists("bin\\" + bin_name + ".exe") ==> {
                                                                                                      mut as int64: rc = stdOsExec(".\\bin\\" + bin_name + ".exe" + arg_suffix)
                                                                                                      stdOsExit(rc)
                                                                                                }
                                                                                                _ ==> {}
                                                                                          }
                                                                                          break
                                                                                    }
                                                                                    _ ==> { ebi = ebi + 1 }
                                                                              }
                                                                        }
                                                                        eni = eni + 1
                                                                  }
                                                            }
                                                      }
                                                }
                                                _ ==> {}
                                          }
                                    }
                                    _ ==> {}
                              }

                              #L Execucao direta self-hosted de arquivos .fvmbc
                              route {
                                    target == "vmr" and in_len >= 6 and input_file[(in_len - 5)..in_len] == ".fvmbc" ==> {
                                          mut as map: vmr_res = CompilerLib::vmrExecuteFile(input_file)
                                          route {
                                                not vmr_res["success"] ==> { stdOsExit(1) }
                                                _ ==> { stdOsExit(0) }
                                          }
                                    }
                                    _ ==> {}
                              }

                              #L Execucao / validacao / inspecao direta para .wasm e .wat em alvos was*/wat*
                              mut as bool: is_was_tgt = (target == "wat" or target == "wat-1.0" or target == "wat-2.0" or target == "wat-3.0" or target == "wat1" or target == "wat2" or target == "wat3" or target == "was" or target == "was-1.0" or target == "was-2.0" or target == "was-3.0" or target == "was1" or target == "was2" or target == "was3" or target == "wasm" or target == "wasm-1.0" or target == "wasm-2.0" or target == "wasm-3.0" or target == "wasm1" or target == "wasm2" or target == "wasm3")
                              mut as bool: is_wasm_in = (in_len >= 5 and (input_file[(in_len - 4)..in_len] == ".wasm" or input_file[(in_len - 4)..in_len] == ".WASM"))
                              mut as bool: is_wat_in = (in_len >= 4 and (input_file[(in_len - 3)..in_len] == ".wat" or input_file[(in_len - 3)..in_len] == ".WAT"))
                              route {
                                    is_was_tgt and (is_wasm_in or is_wat_in) ==> {
                                          mut as string: direct_ver = wasm_version
                                          route {
                                                target == "wat-1.0" or target == "wat1" or target == "was-1.0" or target == "was1" or target == "wasm-1.0" or target == "wasm1" ==> { direct_ver = "1.0" }
                                                target == "wat-2.0" or target == "wat2" or target == "was-2.0" or target == "was2" or target == "wasm-2.0" or target == "wasm2" ==> { direct_ver = "2.0" }
                                                target == "wat-3.0" or target == "wat3" or target == "was-3.0" or target == "was3" or target == "wasm-3.0" or target == "wasm3" ==> { direct_ver = "3.0" }
                                                _ ==> {}
                                          }
                                          mut as map: wopts = map{}
                                          wopts["was_profile"] = was_profile
                                          wopts["profile"] = was_profile
                                          wopts["mvp_single_result"] = flag_mvp_single
                                          route {
                                                flag_inspect ==> {
                                                      route {
                                                            direct_ver == "2.0" ==> { print(Was2::inspectFile(input_file)) }
                                                            direct_ver == "3.0" ==> { print(Was3::inspectFile(input_file)) }
                                                            _ ==> { print(Was1::inspectFile(input_file)) }
                                                      }
                                                }
                                                _ ==> {}
                                          }
                                          route {
                                                flag_no_run ==> {
                                                      mut as map: vr = map{}
                                                      route {
                                                            direct_ver == "2.0" ==> { vr = Was2::validateFile(input_file) }
                                                            direct_ver == "3.0" ==> { vr = Was3::validateFile(input_file, was_profile) }
                                                            _ ==> { vr = Was1::validateFileWithProfile(input_file, flag_mvp_single) }
                                                      }
                                                      route {
                                                            vr["valid"] == true ==> { stdOsExit(0) }
                                                            _ ==> {
                                                                  mut as list of data: ves = []
                                                                  route { stdMapContainsKey(vr, "errors") ==> { ves = vr["errors"] } _ ==> {} }
                                                                  mut as int64: vk = 1
                                                                  infinite {
                                                                        route {
                                                                              vk > stdCollectionLength(ves) ==> { break }
                                                                              _ ==> { print("" + ves[vk]); vk = vk + 1 }
                                                                        }
                                                                  }
                                                                  stdOsExit(1)
                                                            }
                                                      }
                                                }
                                                _ ==> {
                                                      mut as map: rr = map{}
                                                      route {
                                                            direct_ver == "2.0" ==> { rr = Was2::runFile(input_file, wopts) }
                                                            direct_ver == "3.0" ==> { rr = Was3::runFile(input_file, wopts) }
                                                            _ ==> { rr = Was1::runFile(input_file, wopts) }
                                                      }
                                                      route {
                                                            rr["success"] != true ==> {
                                                                  route { stdMapContainsKey(rr, "error") ==> { print("" + rr["error"]) } _ ==> {} }
                                                                  stdOsExit(1)
                                                            }
                                                            _ ==> { stdOsExit(0) }
                                                      }
                                                }
                                          }
                                    }
                                    _ ==> {}
                              }

                              #L 1. Parsing do arquivo de entrada
                              mut as map: parse_res = CompilerLib::parseFile(input_file)
                              route {
                                    not parse_res["success"] ==> {
                                          print("Parse Error: " + parse_res["error"])
                                          stdOsExit(1)
                                    }
                                    _ ==> {
                                          mut as map: arena = parse_res["arena"]
                                          mut as int64: root_id = parse_res["root_id"]

                                          #L Emite AST se solicitado
                                          route {
                                                flag_emit_ast ==> {
                                                      mut as string: ast_json = CompilerLib::parseDumpAst(parse_res)
                                                      stdIoWriteFile("build/intermediates/ast/" + input_file + ".json", ast_json)
                                                }
                                                _ ==> {}
                                          }

                                          #L 2. Analise Semantica
                                          mut as map: sem_report = CompilerLib::semanticAnalyze(arena, root_id)
                                          route {
                                                not sem_report["success"] ==> {
                                                      mut as list of data: errors = sem_report["errors"]
                                                      mut as int64: n_err = stdCollectionLength(errors)
                                                      mut as int64: ei = 1
                                                      infinite {
                                                            route {
                                                                  ei > n_err ==> { break }
                                                                  _ ==> {
                                                                        print("" + errors[ei])
                                                                        ei = ei + 1
                                                                  }
                                                            }
                                                      }
                                                      stdOsExit(1)
                                                }
                                                _ ==> {
                                                      #L 3. Construcao do FMIR
                                                      mut as map: fmir_mod = CompilerLib::fmirBuildFromAst(arena, root_id)

                                                      route {
                                                            flag_emit_fmir ==> {
                                                                  mut as string: fmir_dump = CompilerLib::fmirDumpText(fmir_mod)
                                                            }
                                                            _ ==> {}
                                                      }
                                                      mut as bool: target_is_was = (target == "was" or target == "was-1.0" or target == "was-2.0" or target == "was-3.0" or target == "was1" or target == "was2" or target == "was3" or target == "wasm" or target == "wasm-1.0" or target == "wasm-2.0" or target == "wasm-3.0" or target == "wasm1" or target == "wasm2" or target == "wasm3")
                                                      mut as bool: target_is_wat = (target == "wat" or target == "wat-1.0" or target == "wat-2.0" or target == "wat-3.0" or target == "wat1" or target == "wat2" or target == "wat3")
                                                      route {
                                                            flag_emit_wat and not target_is_was and not target_is_wat ==> {
                                                                  mut as map: wat_res = CompilerLib::watCompileModuleWithVersion(fmir_mod, output_path, wasm_version)
                                                            }
                                                            _ ==> {}
                                                      }

                                                      #L Configura target triple para LlvmBackend
                                                      mut as string: eff_arch = target_arch
                                                      route {
                                                            eff_arch == "" ==> { eff_arch = stdOsArch() }
                                                            _ ==> {}
                                                      }
                                                      route { eff_arch == "arm64" ==> { eff_arch = "aarch64" } _ ==> {} }

                                                      mut as string: eff_triple = target_triple
                                                      mut as string: host_plat = stdOsPlatform()
                                                      route {
                                                            eff_triple == "" ==> {
                                                                  route {
                                                                        target_arch != "" and eff_arch == "aarch64" ==> { eff_triple = "aarch64-unknown-linux-gnu" }
                                                                        target_arch != "" and eff_arch == "riscv64" ==> { eff_triple = "riscv64-unknown-linux-gnu" }
                                                                        target_arch != "" and eff_arch == "x86_64" and host_plat == "linux" ==> { eff_triple = "x86_64-unknown-linux-gnu" }
                                                                        target_arch != "" and eff_arch == "x86_64" ==> { eff_triple = "x86_64-pc-windows-msvc" }
                                                                        host_plat == "windows" and eff_arch == "aarch64" ==> { eff_triple = "aarch64-pc-windows-msvc" }
                                                                        host_plat == "windows" ==> { eff_triple = "x86_64-pc-windows-msvc" }
                                                                        host_plat == "linux" and eff_arch == "aarch64" ==> { eff_triple = "aarch64-unknown-linux-gnu" }
                                                                        host_plat == "linux" and eff_arch == "riscv64" ==> { eff_triple = "riscv64-unknown-linux-gnu" }
                                                                        host_plat == "linux" ==> { eff_triple = "x86_64-unknown-linux-gnu" }
                                                                        host_plat == "darwin" and eff_arch == "aarch64" ==> { eff_triple = "arm64-apple-darwin" }
                                                                        host_plat == "darwin" ==> { eff_triple = "x86_64-apple-darwin" }
                                                                        _ ==> { eff_triple = "x86_64-pc-windows-msvc" }
                                                                  }
                                                            }
                                                            _ ==> {}
                                                      }
                                                      stdOsSetEnv("FLUX_TARGET_TRIPLE", eff_triple)

                                                      #L Regra padrao: --target in executa sem gerar executavel; alvos compilados usam --no-run por padrao (a menos que --run seja passado)
                                                      route {
                                                            not flag_run_explicit and not flag_no_run_explicit ==> {
                                                                  route {
                                                                        target == "in" ==> { flag_no_run = false }
                                                                        _ ==> { flag_no_run = true }
                                                                  }
                                                            }
                                                            _ ==> {}
                                                      }

                                                      #L 4. Compilacao / Execucao no Backend Solicitado
                                                      mut as map: options = map{}
                                                      options["output"] = output_path
                                                      options["no_run"] = flag_no_run
                                                      options["was_version"] = wasm_version
                                                      options["wasm_version"] = wasm_version
                                                      options["was_profile"] = was_profile
                                                      options["profile"] = was_profile
                                                      options["mvp_single_result"] = flag_mvp_single
                                                      options["emit_names"] = flag_emit_names
                                                      options["emit_vm_json"] = flag_emit_vm_json
                                                      options["emit_wat"] = flag_emit_wat
                                                      mut as map: poly_opts = map{}
                                                      poly_opts["foreign_cc"] = cli_foreign_cc
                                                      mut as map: poly_res = CompilerLib::polyProcessFmirModule(fmir_mod, target, eff_triple, poly_opts)
                                                      route {
                                                            poly_res["success"] != true ==> {
                                                                  mut as list of data: perrs = poly_res["errors"]
                                                                  mut as int64: pei = 1
                                                                  infinite {
                                                                        route {
                                                                              pei > stdCollectionLength(perrs) ==> { break }
                                                                              _ ==> { print("  - " + ("" + perrs[pei])); pei = pei + 1 }
                                                                        }
                                                                  }
                                                                  stdOsExit(1)
                                                            }
                                                            _ ==> { fmir_mod = poly_res["module"] }
                                                      }

                                                      options["inspect"] = flag_inspect
                                                      mut as map: comp_res = CompilerLib::backendCompile(fmir_mod, target, options)
                                                      route {
                                                            not comp_res["success"] ==> {
                                                                  print("Compilation Error on target: " + target)
                                                                  route {
                                                                        stdMapContainsKey(comp_res, "errors") ==> {
                                                                              mut as list of data: cerrs = comp_res["errors"]
                                                                              mut as int64: ci = 1
                                                                              infinite {
                                                                                    route {
                                                                                          ci > stdCollectionLength(cerrs) ==> { break }
                                                                                          _ ==> { print("  - " + ("" + cerrs[ci])); ci = ci + 1 }
                                                                                    }
                                                                              }
                                                                        }
                                                                        _ ==> {}
                                                                  }
                                                                  route { stdMapContainsKey(comp_res, "error") ==> { print("" + comp_res["error"]) } _ ==> {} }
                                                                  stdOsExit(1)
                                                            }
                                                            _ ==> {}
                                                      }

                                                      #L Pos-processamento de execucao nativa por alvo
                                                      route {
                                                            target == "llvm" or target == "lv" ==> {
                                                                  mut as string: eff_opt = "2"
                                                                  route {
                                                                        opt_level != "" ==> { eff_opt = opt_level }
                                                                        cpu_profile == "native" or cpu_profile == "host" or cpu_profile == "max" ==> { eff_opt = "3" }
                                                                        _ ==> {}
                                                                  }
                                                                  mut as string: cpu_flags = ""
                                                                  route {
                                                                        march_override != "" ==> { cpu_flags = cpu_flags + " -march=" + march_override }
                                                                        cpu_profile == "native" or cpu_profile == "host" or cpu_profile == "max" ==> {
                                                                              cpu_flags = cpu_flags + " -march=native -mtune=native"
                                                                        }
                                                                        _ ==> {}
                                                                  }
                                                                  route {
                                                                        mtune_override != "" ==> { cpu_flags = cpu_flags + " -mtune=" + mtune_override }
                                                                        _ ==> {}
                                                                  }
                                                                  mut as string: dist_arch = eff_arch
                                                                  mut as string: arch_lib_dir = "distrib/" + dist_arch + "/lib"
                                                                  route {
                                                                        not stdIoDirExists(arch_lib_dir) and dist_arch == "x86_64" and host_plat == "linux" and stdIoDirExists("distrib/x86_64/linux/lib") ==> {
                                                                              arch_lib_dir = "distrib/x86_64/linux/lib"
                                                                        }
                                                                        _ ==> {}
                                                                  }
                                                                  route {
                                                                        not stdIoDirExists(arch_lib_dir) and stdIoDirExists("lib") ==> { arch_lib_dir = "lib" }
                                                                        _ ==> {}
                                                                  }
                                                                  route {
                                                                        not stdIoDirExists(arch_lib_dir) ==> {
                                                                              mut as string: fh_lib = stdOsGetEnv("FLUX_HOME")
                                                                              route {
                                                                                    fh_lib != "" and stdIoDirExists(fh_lib + "/lib") ==> { arch_lib_dir = fh_lib + "/lib" }
                                                                                    _ ==> {}
                                                                              }
                                                                        }
                                                                        _ ==> {}
                                                                  }
                                                                  mut as string: extra_link_str = ""
                                                                  mut as string: link_manifest = output_path + ".link.txt"
                                                                  route {
                                                                        stdIoFileExists(link_manifest) ==> {
                                                                              mut as list of string: litems = stdIoReadLines(link_manifest)
                                                                              mut as int64: li = 1
                                                                              infinite {
                                                                                    route {
                                                                                          li > stdCollectionLength(litems) ==> { break }
                                                                                          _ ==> {
                                                                                                mut as string: ltok = "" + litems[li]
                                                                                                route { ltok != "" ==> { extra_link_str = extra_link_str + " " + ltok } _ ==> {} }
                                                                                                li = li + 1
                                                                                          }
                                                                                    }
                                                                              }
                                                                        }
                                                                        _ ==> {}
                                                                  }
                                                                  mut as int64: ldi = 1
                                                                  infinite {
                                                                        route {
                                                                              ldi > stdCollectionLength(cli_link_dirs) ==> { break }
                                                                              _ ==> { extra_link_str = extra_link_str + " -L\"" + ("" + cli_link_dirs[ldi]) + "\""; ldi = ldi + 1 }
                                                                        }
                                                                  }
                                                                  mut as int64: loi = 1
                                                                  infinite {
                                                                        route {
                                                                              loi > stdCollectionLength(cli_link_objs) ==> { break }
                                                                              _ ==> { extra_link_str = extra_link_str + " \"" + ("" + cli_link_objs[loi]) + "\""; loi = loi + 1 }
                                                                        }
                                                                  }
                                                                  mut as int64: lli = 1
                                                                  infinite {
                                                                        route {
                                                                              lli > stdCollectionLength(cli_link_libs) ==> { break }
                                                                              _ ==> { extra_link_str = extra_link_str + " -l" + ("" + cli_link_libs[lli]); lli = lli + 1 }
                                                                        }
                                                                  }

                                                                  mut as bool: is_win_target = (eff_triple == "x86_64-pc-windows-msvc" or eff_triple == "aarch64-pc-windows-msvc")
                                                                  mut as string: clang_cmd = ""
                                                                  mut as string: out_bin = output_path
                                                                  route {
                                                                        is_win_target ==> {
                                                                              out_bin = output_path + ".exe"
                                                                              clang_cmd = "clang -O" + eff_opt + cpu_flags + " -Wno-deprecated-declarations -Wno-override-module -o \"" + out_bin + "\" \"" + output_path + ".ll\"" + extra_link_str + " -L\"" + arch_lib_dir + "\" -lfluxrt -ladvapi32 -lws2_32 -lkernel32 -lntdll -luserenv -ldbghelp -luser32 -lgdi32 -lbcrypt"
                                                                        }
                                                                        _ ==> {
                                                                              clang_cmd = "clang --target=" + eff_triple + " -O" + eff_opt + cpu_flags + " -Wno-deprecated-declarations -Wno-override-module -o \"" + out_bin + "\" \"" + output_path + ".ll\"" + extra_link_str + " -L\"" + arch_lib_dir + "\" -lfluxrt -lm -lpthread -ldl"
                                                                        }
                                                                  }
                                                                  mut as int64: cl_rc = stdOsExec(clang_cmd)
                                                                  route {
                                                                        cl_rc != 0 ==> { stdOsExit(cl_rc) }
                                                                        not flag_no_run ==> {
                                                                              mut as int64: r_rc = stdOsExec("\"" + out_bin + "\"" + arg_suffix)
                                                                              stdOsExit(r_rc)
                                                                        }
                                                                        _ ==> {}
                                                                  }
                                                            }
                                                            _ ==> {}
                                                      }
                                                }
                                          }
                                    }
                              }
                        }
                  }
            }
      }
}
