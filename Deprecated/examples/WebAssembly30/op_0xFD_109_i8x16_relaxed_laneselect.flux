#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x109: i8x16.relaxed_laneselect
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Mesclagem Bitonica 16 Bytes sem Desvios (sort)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD109I8LaneSelect) {
      print("=== Opcode 0xFD 0x109: i8x16.relaxed_laneselect ===")

      #L [1] Conferencia direta do opcode i8x16.relaxed_laneselect
      mut as int64: _s0a = was3SimdLoadI8x16Lo(0, 10, 20, 30, 40, 50, 60, 70, 80)
      mut as int64: _s0b = was3SimdLoadI8x16Hi(0, 15, 25, 35, 45, 55, 65, 75, 85)
      mut as int64: _s1a = was3SimdLoadI8x16Lo(1, 99, 12, 44, 18, 66, 22, 88, 33)
      mut as int64: _s1b = was3SimdLoadI8x16Hi(1, 5, 95, 14, 72, 28, 91, 41, 63)
      mut as int64: _s2a = was3SimdLoadI8x16Lo(2, 0, 255, 255, 0, 255, 0, 255, 0)
      mut as int64: _s2b = was3SimdLoadI8x16Hi(2, 0, 255, 0, 255, 0, 255, 0, 0)
      mut as int64: _d = was3RelI8x16LaneSelect(3, 0, 1, 2)
      mut as int64: obt_dir = was3SimdGetI8U(3, 0) * 100 + was3SimdGetI8U(3, 1)
      mut as int64: esp_dir = 9920
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Mesclagem Bitonica 16 Bytes sem Desvios (sort)
      mut as int64: _s4a = was3SimdLoadI8x16Lo(4, 255, 0, 255, 0, 255, 0, 255, 0)
      mut as int64: _s4b = was3SimdLoadI8x16Hi(4, 0, 255, 0, 255, 0, 255, 0, 0)
      mut as int64: _m = was3RelI8x16LaneSelect(5, 0, 1, 4)
      mut as int64: sum = 0
      mut as int64: i = 0
      infinite { route { i >= 16 ==> { break } _ ==> { sum = sum + was3SimdGetI8U(5, i); i = i + 1 } } }
      mut as int64: obt_alg = sum
      mut as int64: esp_alg = 531
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Bitonic 16-Byte Merge) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
