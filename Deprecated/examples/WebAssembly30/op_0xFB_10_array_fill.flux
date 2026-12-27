#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x10: array.fill
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Reset em Lote de Matriz de Visitados BFS via array.fill (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB10ArrayFill) {
      print("=== Opcode 0xFB 0x10: array.fill ===")

      #L [1] Conferencia direta do opcode array.fill
      mut as int64: a = was3GcArrNewDefault(2, 6)
      mut as int64: _f = was3GcArrFill(a, 1, 55, 4)
      mut as int64: obt_dir = was3GcArrGet(a, 0) + was3GcArrGet(a, 1) + was3GcArrGet(a, 4) + was3GcArrGet(a, 5)
      mut as int64: esp_dir = 110
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Reset em Lote de Matriz de Visitados BFS via array.fill (path)
      mut as int64: vis = was3GcArrNewDefault(2, 8)
      mut as int64: _w1 = was3GcArrFill(vis, 0, 1, 4)
      mut as int64: sum1 = was3GcArrGet(vis, 0) + was3GcArrGet(vis, 3) + was3GcArrGet(vis, 4)
      mut as int64: _rst = was3GcArrFill(vis, 0, 0, 8)
      mut as int64: _w2 = was3GcArrFill(vis, 4, 3, 4)
      mut as int64: obt_alg = sum1 * 100 + was3GcArrGet(vis, 2) + was3GcArrGet(vis, 4) + was3GcArrGet(vis, 7)
      mut as int64: esp_alg = 206
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (BFS Visited Fill Reset) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
