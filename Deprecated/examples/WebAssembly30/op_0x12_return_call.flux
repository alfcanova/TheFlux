#L ==============================================================================
#L WebAssembly 3.0 Opcode 0x12: return_call
#L Categoria: Tail Calls W3C 3.0 | Algoritmo: Busca Binaria & Euclidiana Tail-Recursive O(1) Pilha (search)
#L ==============================================================================

use Was3Intrinsics
function (binSearchTail) (as list of data: arr, as int64: tgt, as int64: lo, as int64: hi) as int64 {
      route {
            lo > hi ==> { emit(nice, -1, "ok") }
            _ ==> {}
      }
      mut as int64: mid = (lo + hi) /i 2
      mut as int64: v = arr[mid] as int64
      route {
            v == tgt ==> { emit(nice, mid, "ok") }
            v < tgt ==> { emit(nice, binSearchTail(arr, tgt, mid + 1, hi), "ok") }
            _ ==> { emit(nice, binSearchTail(arr, tgt, lo, mid - 1), "ok") }
      }
}

program (Op0x12ReturnCall) {
      print("=== Opcode 0x12: return_call ===")

      #L [1] Conferencia direta do opcode return_call
      mut as int64: esp_dir = 26
      mut as int64: obt_dir = was3TailGcd(252, 105, 5)
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Busca Binaria & Euclidiana Tail-Recursive O(1) Pilha (search)
      mut as list of data: arr = [4, 11, 17, 23, 31, 37, 45, 58]
      mut as int64: idx = binSearchTail(arr, 37, 1, 8)
      mut as int64: g = was3TailGcd(144, 60, idx)
      mut as int64: obt_alg = idx * 100 + g
      mut as int64: esp_alg = 618
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Tail Binary Search + GCD) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
