#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x3A: i32.store8
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: RLE Encode Bytes
#L ==============================================================================

use Was1Intrinsics

function (rleStorePair) () as int64 {
      was1MemStore8I32(16, 4)
      was1MemStore8I32(17, 65)
      emit(nice, was1MemLoad8UI32(16) * 100 + was1MemLoad8UI32(17), "ok")
}

program (Op0x3AI32Store8) {
      print("=== Opcode 0x3A: i32.store8 (Linear Memory) ===")
      mut as int64: esp_dir = 1200
      mut as int64: obt_dir = was1MemStore8I32(0, 200) * 1000 + was1MemLoad8UI32(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 465
      mut as int64: obt_alg = rleStorePair()
      print("Algoritmo (RLE Encode Bytes) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
