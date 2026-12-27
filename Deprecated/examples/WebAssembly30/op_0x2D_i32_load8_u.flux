#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x2D: i32.load8_u
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Byte Checksum Search
#L ==============================================================================

use Was1Intrinsics

function (byteChecksumU8) () as int64 {
      was1MemStore8I32(16, 87)
      was1MemStore8I32(17, 65)
      was1MemStore8I32(18, 83)
      emit(nice, was1MemLoad8UI32(16) + was1MemLoad8UI32(17) + was1MemLoad8UI32(18), "ok")
}

program (Op0x2DI32Load8U) {
      print("=== Opcode 0x2D: i32.load8_u (Linear Memory) ===")
      was1MemStore8I32(0, 250)
      mut as int64: esp_dir = 250
      mut as int64: obt_dir = was1MemLoad8UI32(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 235
      mut as int64: obt_alg = byteChecksumU8()
      print("Algoritmo (Byte Checksum Search) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
