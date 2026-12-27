#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x10C: i64x2.relaxed_laneselect
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Selecao Branchless de Chave+Indice Argmin 64-bit (search)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD10CI64LaneSelect) {
      print("=== Opcode 0xFD 0x10C: i64x2.relaxed_laneselect ===")

      #L [1] Conferencia direta do opcode i64x2.relaxed_laneselect
      mut as int64: _a = was3SimdLoadI64x2(0, 42000, 1001)
      mut as int64: _b = was3SimdLoadI64x2(1, 19000, 2002)
      mut as int64: _m = was3SimdLoadI64x2(2, 0, -1)
      mut as int64: _d = was3RelI64x2LaneSelect(3, 0, 1, 2)
      mut as int64: obt_dir = was3SimdGetI64(3, 0) + was3SimdGetI64(3, 1)
      mut as int64: esp_dir = 20001
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Selecao Branchless de Chave+Indice Argmin 64-bit (search)
      mut as int64: _m2 = was3SimdLoadI64x2(4, -1, -1)
      mut as int64: _d2 = was3RelI64x2LaneSelect(5, 1, 0, 4)
      mut as int64: obt_alg = was3SimdGetI64(5, 0) + was3SimdGetI64(5, 1)
      mut as int64: esp_alg = 21002
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Vector Argmin Select) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
