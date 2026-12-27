#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x0B: end
#L Secao W3C 1.0: 5.4.1 | Assinatura: block/loop/if/func terminator
#L Algoritmo Complementar: Nested Scope Accumulation
#L ==============================================================================

use Was1Intrinsics

function (scopedBlockHash) (as int64: a, as int64: b) as int64 {
      mut as int64: step1 = was1BlockEndSum(a * 17, b)
      emit(nice, was1BlockEndSum(step1, 31), "ok")
}

program (Op0x0BEnd) {
      print("=== Opcode 0x0B: end (Block Delimiter End) ===")
      mut as int64: esp_dir = 55
      mut as int64: obt_dir = was1BlockEndSum(22, 33)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 130
      mut as int64: obt_alg = scopedBlockHash(5, 14)
      print("Algoritmo (Nested Scope Fold Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
