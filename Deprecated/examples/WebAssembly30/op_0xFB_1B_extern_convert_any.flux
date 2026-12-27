#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x1B: extern.convert_any
#L Categoria: Wasm GC Interop W3C 3.0 | Algoritmo: Exportacao Opaque Handle de Nos de Caminho GC (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB1BExternConvertAny) {
      print("=== Opcode 0xFB 0x1B: extern.convert_any ===")

      #L [1] Conferencia direta do opcode extern.convert_any
      mut as int64: nd = was3GcStructNewNode(1, 321)
      mut as int64: ext = was3GcAnyToExtern(nd)
      mut as int64: back = was3GcExternToAny(ext)
      mut as int64: obt_dir = was3GcStructGet(back, 1)
      mut as int64: esp_dir = 321
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Exportacao Opaque Handle de Nos de Caminho GC (path)
      mut as int64: eh1 = was3GcAnyToExtern(was3GcStructNewNode(1, 45))
      mut as int64: eh2 = was3GcAnyToExtern(was3GcStructNewNode(2, 65))
      mut as int64: eh3 = was3GcAnyToExtern(was3GcStructNewNode(3, 90))
      mut as list of data: opaque = [eh1, eh2, eh3]
      mut as int64: sum = 0
      mut as int64: i = 1
      infinite {
            route {
                  i > 3 ==> { break }
                  _ ==> {
                        sum = sum + was3GcStructGet(was3GcExternToAny(opaque[i] as int64), 1)
                        i = i + 1
                  }
            }
      }
      mut as int64: obt_alg = sum
      mut as int64: esp_alg = 200
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Any-to-Extern Path Handle) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
