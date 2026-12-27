#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x3B: i32.store16
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: TLV Packet Emit 16-bit
#L ==============================================================================

use Was1Intrinsics

function (tlvStore16) () as int64 {
      was1MemStore16I32(16, 7)
      was1MemStore16I32(18, 512)
      emit(nice, was1MemLoad16UI32(16) + was1MemLoad16UI32(18), "ok")
}

program (Op0x3BI32Store16) {
      print("=== Opcode 0x3B: i32.store16 (Linear Memory) ===")
      mut as int64: esp_dir = 24096
      mut as int64: obt_dir = was1MemStore16I32(0, 4096) * 10000 + was1MemLoad16UI32(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 519
      mut as int64: obt_alg = tlvStore16()
      print("Algoritmo (TLV Packet Emit 16-bit) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
