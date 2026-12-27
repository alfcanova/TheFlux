module (ReproMapAndLen) {
      op run () as int64 ==> {
            mut as map: m = map{}
            m["init_expr"] = [10, 20, 30]
            mut as int64: res = 0
            route {
                  stdMapContainsKey(m, "init_expr") and stdCollectionLength(m["init_expr"]) > 0 ==> {
                        res = 1
                  }
                  _ ==> {
                        res = 0
                  }
            }
            stdPrintLine("COMPOUND=" + res)
            mut as int64: res2 = 0
            route {
                  stdMapContainsKey(m, "init_expr") ==> {
                        mut as list of data: xs = m["init_expr"]
                        route {
                              stdCollectionLength(xs) > 0 ==> { res2 = 1 }
                              _ ==> {}
                        }
                  }
                  _ ==> {}
            }
            stdPrintLine("NESTED=" + res2)
            emit(nice, res, "ok")
      }
}

main {
      ReproMapAndLen::run()
}
