#L ==============================================================================
#L Exemplo 04: WebAssembly 3.0 Tail Calls (return_call em Espaco de Pilha O(1))
#L ==============================================================================

function (sumTail) (as int64: n, as int64: acc) as int64 {
      route {
            n <= 0 ==> { emit(nice, acc, "ok") }
            _ ==> { emit(nice, sumTail(n - 1, acc + n), "ok") }
      }
}

program (DemoTailCallDeepRecursion) {
      #L 6.000 chamadas recursivas em cauda (excede o limite de pilha sem tail-call no V8 e nativo!)
      #L executadas em espaco de pilha O(1) via instrucao Wasm 3.0 `return_call`!
      mut as int64: total = sumTail(6000, 0)
      print("tail_call_6000=" + total)
}
