#L ==============================================================================
#L WebAssembly 1.0 Showcase 07: Strings, Listas, Mapas, Structs, Recursao e '?'
#L Executado 100% em opcodes estritos Wasm 1.0 (loops de memoria, single-result, zero _cached_pre_out)
#L ==============================================================================

struct (Sensor10) {
      as string: tag
      as float64: reading
}

function (fib10) (as int64: n) as int64 {
      route {
            n <= 1 ==> { emit(nice, n, "base") }
            _ ==> { emit(nice, fib10(n - 1) + fib10(n - 2), "step") }
      }
}

function (checkedRatio10) (as int64: num, as int64: den) as int64 {
      mut as int64: q = (num /i den) ? {
            ==> emit(fail, 0, "div_zero_wasm10")
            ==> emit(nice, q, "ratio_ok")
      }
}

program (Wasm10CollectionsStructsAndErrors) {
      print("=== [Wasm 1.0 #07] Pure Wasm 1.0 Collections, Structs & Short-Circuit ===")
      mut as list of data: items = [10, 20, 30]
      items = stdListPushBack(items, 40)
      print("list len=" + stdCollectionLength(items) + ", item[4]=" + items[4])

      mut as map: cfg = map{}
      cfg["spec"] = "W3C-1.0"
      cfg["opcodes"] = 172
      print("map spec=" + cfg["spec"] + ", opcodes=" + cfg["opcodes"])

      mut as Sensor10: s = Sensor10{ tag: "thermo", reading: 36.5 }
      print("struct " + s.tag + "=" + s.reading)

      print("fib10(10)=" + fib10(10))

      mut as int64: ok_r = checkedRatio10(84, 7)
      print("ok_r -> " + ok_r.sta + ":" + ok_r.val + ":" + ok_r.msg)

      mut as int64: bad_r = checkedRatio10(84, 0)
      print("bad_r -> " + bad_r.sta + ":" + bad_r.msg)
}
