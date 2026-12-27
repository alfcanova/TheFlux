#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x40: memory.grow
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: [i32] -> [i32]
#L Algoritmo Complementar: Dynamic Table Page Growth
#L ==============================================================================

use Was1Intrinsics

function (ensureArenaPages) (as int64: extra_pages) as int64 {
      mut as int64: prev_p = was1MemGrowPages(extra_pages)
      mut as int64: now_p = was1MemPages()
      emit(nice, now_p - prev_p, "ok")
}

program (Op0x40MemoryGrow) {
      mut as int64: p0 = was1MemPages()
      print("=== Opcode 0x40: memory.grow (Grow Pages) ===")
      mut as int64: old_p = was1MemGrowPages(2)
      mut as int64: esp_dir = p0
      mut as int64: obt_dir = old_p
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 3
      mut as int64: obt_alg = ensureArenaPages(3)
      print("Algoritmo (Dynamic Page Resize) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
