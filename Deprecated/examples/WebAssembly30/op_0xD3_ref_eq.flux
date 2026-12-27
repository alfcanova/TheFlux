#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xD3: ref.eq
#L Categoria: GC Reference Equality W3C 3.0 | Algoritmo: Deteccao de Ciclo Floyd Tortoise-Hare em Lista GC (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xD3RefEq) {
      print("=== Opcode 0xD3: ref.eq ===")

      #L [1] Conferencia direta do opcode ref.eq
      mut as int64: n1 = was3GcStructNewNode(1, 10)
      mut as int64: n2 = was3GcStructNewNode(1, 10)
      mut as int64: i1 = was3GcRefI31(42)
      mut as int64: i2 = was3GcRefI31(42)
      mut as int64: obt_dir = was3RefEqHandles(n1, n1) * 1000 + was3RefEqHandles(n1, n2) * 100 + was3RefEqHandles(i1, i2) * 10 + was3RefEqHandles(was3RefNull(), was3RefNull())
      mut as int64: esp_dir = 1011
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Deteccao de Ciclo Floyd Tortoise-Hare em Lista GC (path)
      mut as int64: d = was3GcStructNewHash(1, 40, 400, 0)
      mut as int64: c = was3GcStructNewHash(1, 30, 300, d)
      mut as int64: b = was3GcStructNewHash(1, 20, 200, c)
      mut as int64: a = was3GcStructNewHash(1, 10, 100, b)
      mut as int64: _lnk = was3GcStructSet(d, 3, b)
      mut as int64: slow = a
      mut as int64: fast = a
      mut as int64: steps = 0
      infinite {
            slow = was3GcStructGet(slow, 3)
            fast = was3GcStructGet(was3GcStructGet(fast, 3), 3)
            steps = steps + 1
            route {
                  was3RefEqHandles(slow, fast) == 1 ==> { break }
                  steps > 10 ==> { break }
                  _ ==> {}
            }
      }
      slow = a
      infinite {
            route {
                  was3RefEqHandles(slow, fast) == 1 ==> { break }
                  _ ==> {
                        slow = was3GcStructGet(slow, 3)
                        fast = was3GcStructGet(fast, 3)
                  }
            }
      }
      mut as int64: obt_alg = was3GcStructGet(slow, 2)
      mut as int64: esp_alg = 200
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Floyd Cycle Detection) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
