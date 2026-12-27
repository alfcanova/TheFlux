#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x10B: i32x4.relaxed_laneselect
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Compare-Exchange Branchless de Chaves 32-bit (sort)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD10BI32LaneSelect) {
      print("=== Opcode 0xFD 0x10B: i32x4.relaxed_laneselect ===")

      #L [1] Conferencia direta do opcode i32x4.relaxed_laneselect
      mut as int64: _a = was3SimdLoadI32x4(0, 90, 15, 70, 25)
      mut as int64: _b = was3SimdLoadI32x4(1, 30, 80, 40, 60)
      mut as int64: _m = was3SimdLoadI32x4(2, 0, -1, 0, -1)
      mut as int64: _mn = was3RelI32x4LaneSelect(3, 0, 1, 2)
      mut as int64: obt_dir = was3SimdGetI32(3, 0) + was3SimdGetI32(3, 1) + was3SimdGetI32(3, 2) + was3SimdGetI32(3, 3)
      mut as int64: esp_dir = 110
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Compare-Exchange Branchless de Chaves 32-bit (sort)
      mut as int64: _mx = was3RelI32x4LaneSelect(4, 1, 0, 2)
      mut as int64: obt_alg = was3SimdGetI32(4, 0) + was3SimdGetI32(4, 1) + was3SimdGetI32(4, 2) + was3SimdGetI32(4, 3)
      mut as int64: esp_alg = 300
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Branchless Compare-Swap) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
