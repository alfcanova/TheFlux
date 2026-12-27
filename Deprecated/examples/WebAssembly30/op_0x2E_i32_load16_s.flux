#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x2E: i32.load16_s
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Signed Audio Envelope
#L ==============================================================================

use Was1Intrinsics

function (signedStepSum16) () as int64 {
      was1MemStore16I32(16, 120)
      was1MemStore16I32(18, 65516)
      emit(nice, was1MemLoad16SI32(16) + was1MemLoad16SI32(18), "ok")
}

program (Op0x2EI32Load16S) {
      print("=== Opcode 0x2E: i32.load16_s (Linear Memory) ===")
      was1MemStore16I32(0, 65500)
      mut as int64: esp_dir = -36
      mut as int64: obt_dir = was1MemLoad16SI32(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 100
      mut as int64: obt_alg = signedStepSum16()
      print("Algoritmo (Signed Audio Envelope) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
