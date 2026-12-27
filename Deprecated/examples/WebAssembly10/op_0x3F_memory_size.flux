#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x3F: memory.size
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: [] -> [i32]
#L Algoritmo Complementar: Linear Memory Capacity
#L ==============================================================================

use Was1Intrinsics

function (linearCapacityBytes) () as int64 {
      mut as int64: pages = was1MemPages()
      emit(nice, pages * 65536, "ok")
}

program (Op0x3FMemorySize) {
      print("=== Opcode 0x3F: memory.size (Memory Page Size) ===")
      mut as int64: esp_dir = 4
      mut as int64: obt_dir = was1MemPages()
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 262144
      mut as int64: obt_alg = linearCapacityBytes()
      print("Algoritmo (Page Capacity Bytes) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
