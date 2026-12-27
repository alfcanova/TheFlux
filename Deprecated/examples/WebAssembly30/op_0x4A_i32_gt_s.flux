#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x4A: i32.gt_s
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: QuickSort Pivot Partition Count
#L ==============================================================================

use Was1Intrinsics

function (countAbovePivotS32) (as list of data: xs, as int64: p) as int64 {
      mut as int64: c = 0
      mut as int64: i = 1
      mut as int64: n = stdCollectionLength(xs)
      infinite { route { i > n ==> { break } _ ==> { c = c + was1I32GtS(xs[i] as int64, p); i = i + 1 } } }
      emit(nice, c, "ok")
}

program (Op0x4AI32GtS) {
      print("=== Opcode 0x4A: i32.gt_s (i32 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I32GtS(15, -5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 3
      mut as int64: obt_alg = countAbovePivotS32([-4, 12, 3, 25, 8], 7)
      print("Algoritmo (QuickSort Pivot Partition Count) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
