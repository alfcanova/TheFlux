#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x2C: i32.load8_s
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Signed Delta Decode
#L ==============================================================================

use Was1Intrinsics

function (deltaDecodeI8) () as int64 {
      was1MemStore8I32(16, 20)
      was1MemStore8I32(17, 251)
      was1MemStore8I32(18, 4)
      emit(nice, was1MemLoad8SI32(16) + was1MemLoad8SI32(17) + was1MemLoad8SI32(18), "ok")
}

program (Op0x2CI32Load8S) {
      print("=== Opcode 0x2C: i32.load8_s (Linear Memory) ===")
      was1MemStore8I32(0, 250)
      mut as int64: esp_dir = -6
      mut as int64: obt_dir = was1MemLoad8SI32(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 19
      mut as int64: obt_alg = deltaDecodeI8()
      print("Algoritmo (Signed Delta Decode) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
