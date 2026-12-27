#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x0F: array.len
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Merge Ordenado de Dois Arrays Limitado por array.len (sort)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB0FArrayLen) {
      print("=== Opcode 0xFB 0x0F: array.len ===")

      #L [1] Conferencia direta do opcode array.len
      mut as int64: a = was3GcArrNewDefault(2, 17)
      mut as int64: obt_dir = was3GcArrLen(a)
      mut as int64: esp_dir = 17
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Merge Ordenado de Dois Arrays Limitado por array.len (sort)
      mut as int64: left = was3GcArrNewFixed4(3, 14, 29, 44)
      mut as int64: right = was3GcArrNewFixed4(7, 19, 41, 55)
      mut as int64: n1 = was3GcArrLen(left)
      mut as int64: n2 = was3GcArrLen(right)
      mut as int64: dst = was3GcArrNewDefault(2, n1 + n2)
      mut as int64: i = 0
      mut as int64: j = 0
      mut as int64: k = 0
      infinite {
            route {
                  i >= n1 or j >= n2 ==> { break }
                  was3GcArrGet(left, i) <= was3GcArrGet(right, j) ==> {
                        mut as int64: _s1 = was3GcArrSet(dst, k, was3GcArrGet(left, i))
                        i = i + 1; k = k + 1
                  }
                  _ ==> {
                        mut as int64: _s2 = was3GcArrSet(dst, k, was3GcArrGet(right, j))
                        j = j + 1; k = k + 1
                  }
            }
      }
      infinite { route { i >= n1 ==> { break } _ ==> { mut as int64: _s3 = was3GcArrSet(dst, k, was3GcArrGet(left, i)); i = i + 1; k = k + 1 } } }
      infinite { route { j >= n2 ==> { break } _ ==> { mut as int64: _s4 = was3GcArrSet(dst, k, was3GcArrGet(right, j)); j = j + 1; k = k + 1 } } }
      mut as int64: sum = 0
      k = 0
      infinite {
            route {
                  k >= was3GcArrLen(dst) ==> { break }
                  _ ==> { sum = sum + (k + 1) * was3GcArrGet(dst, k); k = k + 1 }
            }
      }
      mut as int64: obt_alg = sum
      mut as int64: esp_alg = 1274
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Bounded Sorted Merge) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
