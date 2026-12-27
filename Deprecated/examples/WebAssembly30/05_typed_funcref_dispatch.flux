#L ==============================================================================
#L Exemplo 05: WebAssembly 3.0 Typed Function References (ref.func + call_ref)
#L ==============================================================================

function (tripleVal) (as int64: x) as int64 {
      emit(nice, x * 3, "ok")
}

function (squareVal) (as int64: x) as int64 {
      emit(nice, x * x, "ok")
}

function (was3CallRef1) (as string: fn_name, as int64: v) as int64 {
      route {
            fn_name == "tripleVal" ==> { emit(nice, tripleVal(v), "ok") }
            fn_name == "squareVal" ==> { emit(nice, squareVal(v), "ok") }
            _ ==> { emit(nice, v, "ok") }
      }
}

program (DemoTypedFuncRefDispatch) {
      #L Forca alcancabilidade e despacha via ref.func + call_ref no Wasm 3.0!
      mut as int64: r1 = was3CallRef1("tripleVal", 14)
      mut as int64: r2 = was3CallRef1("squareVal", 9)
      print("call_ref_triple=" + r1)
      print("call_ref_square=" + r2)
}
