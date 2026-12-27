#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x10A: i16x8.relaxed_laneselect
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Relaxamento Paralelo de Pesos de Caminho 8x16 (path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD10AI16LaneSelect) {
      print("=== Opcode 0xFD 0x10A: i16x8.relaxed_laneselect ===")

      #L [1] Conferencia direta do opcode i16x8.relaxed_laneselect
      mut as int64: _a = was3SimdLoadI16x8(0, 30, 12, 45, 9, 60, 18, 27, 4)
      mut as int64: _b = was3SimdLoadI16x8(1, 15, 22, 19, 31, 40, 29, 11, 17)
      mut as int64: _m = was3SimdLoadI16x8(2, 0, -1, 0, -1, 0, -1, 0, -1)
      mut as int64: _d = was3RelI16x8LaneSelect(3, 0, 1, 2)
      mut as int64: obt_dir = was3SimdGetI16S(3, 0) + was3SimdGetI16S(3, 1) + was3SimdGetI16S(3, 2) + was3SimdGetI16S(3, 3)
      mut as int64: esp_dir = 55
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Relaxamento Paralelo de Pesos de Caminho 8x16 (path)
      mut as int64: sum = 0
      mut as int64: k = 0
      infinite { route { k >= 8 ==> { break } _ ==> { sum = sum + was3SimdGetI16S(3, k); k = k + 1 } } }
      mut as int64: obt_alg = sum
      mut as int64: esp_alg = 128
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Parallel 8x16 Path Relax) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
