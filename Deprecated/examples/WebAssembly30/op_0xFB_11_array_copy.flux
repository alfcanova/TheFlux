#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x11: array.copy
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Insercao Ordenada em Gap-Buffer com Sobreposicao array.copy (sort)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB11ArrayCopy) {
      print("=== Opcode 0xFB 0x11: array.copy ===")

      #L [1] Conferencia direta do opcode array.copy
      mut as int64: src = was3GcArrNewFixed4(10, 20, 30, 40)
      mut as int64: dst = was3GcArrNewDefault(2, 4)
      mut as int64: _cp = was3GcArrCopy(dst, 0, src, 1, 3)
      mut as int64: obt_dir = was3GcArrGet(dst, 0) + was3GcArrGet(dst, 1) + was3GcArrGet(dst, 2) + was3GcArrGet(dst, 3)
      mut as int64: esp_dir = 90
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Insercao Ordenada em Gap-Buffer com Sobreposicao array.copy (sort)
      mut as int64: buf = was3GcArrNewDefault(2, 5)
      mut as int64: _0 = was3GcArrSet(buf, 0, 10)
      mut as int64: _1 = was3GcArrSet(buf, 1, 20)
      mut as int64: _2 = was3GcArrSet(buf, 2, 30)
      mut as int64: _3 = was3GcArrSet(buf, 3, 40)
      mut as int64: _sh = was3GcArrCopy(buf, 3, buf, 2, 2)
      mut as int64: _in = was3GcArrSet(buf, 2, 25)
      mut as int64: obt_alg = was3GcArrGet(buf, 0) * 1 + was3GcArrGet(buf, 1) * 2 + was3GcArrGet(buf, 2) * 3 + was3GcArrGet(buf, 3) * 4 + was3GcArrGet(buf, 4) * 5
      mut as int64: esp_alg = 445
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Gap-Buffer Overlapping Copy) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
