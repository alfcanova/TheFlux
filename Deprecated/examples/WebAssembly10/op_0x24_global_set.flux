#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x24: global.set
#L Secao W3C 1.0: 2.4.3 / 5.4.3 | Assinatura: [t] -> []
#L Algoritmo Complementar: Bump-Pointer Global Arena
#L ==============================================================================

use Was1Intrinsics

function (bumpAllocGlobal) (as int64: sz) as int64 {
      mut as int64: cur = was1GlobalCounterGet()
      mut as int64: nxt = was1GlobalCounterSet(cur + sz)
      emit(nice, cur * 1000 + nxt, "ok")
}

program (Op0x24GlobalSet) {
      print("=== Opcode 0x24: global.set (Global Set) ===")
      mut as int64: esp_dir = 64
      mut as int64: obt_dir = was1GlobalCounterSet(64)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 64096
      mut as int64: obt_alg = bumpAllocGlobal(32)
      print("Algoritmo (Global Bump Allocator) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
