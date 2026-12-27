#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x2F: i32.load16_u
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Unsigned LUT Indexer
#L ==============================================================================

use Was1Intrinsics

function (lutMaxU16) () as int64 {
      was1MemStore16I32(16, 1024)
      was1MemStore16I32(18, 40960)
      mut as int64: a = was1MemLoad16UI32(16)
      mut as int64: b = was1MemLoad16UI32(18)
      route { a > b ==> { emit(nice, a, "ok") } _ ==> { emit(nice, b, "ok") } }
}

program (Op0x2FI32Load16U) {
      print("=== Opcode 0x2F: i32.load16_u (Linear Memory) ===")
      was1MemStore16I32(0, 65000)
      mut as int64: esp_dir = 65000
      mut as int64: obt_dir = was1MemLoad16UI32(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 40960
      mut as int64: obt_alg = lutMaxU16()
      print("Algoritmo (Unsigned LUT Indexer) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
