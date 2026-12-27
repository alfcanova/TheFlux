#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x30: i64.load8_s
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Signed Byte RLE Fold
#L ==============================================================================

use Was1Intrinsics

function (signedRleFoldI64) () as int64 {
      was1MemStore8(16, 15)
      was1MemStore8(17, 251)
      emit(nice, was1MemLoad8S(16) + was1MemLoad8S(17), "ok")
}

program (Op0x30I64Load8S) {
      print("=== Opcode 0x30: i64.load8_s (Linear Memory) ===")
      was1MemStore8(0, 246)
      mut as int64: esp_dir = -10
      mut as int64: obt_dir = was1MemLoad8S(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 10
      mut as int64: obt_alg = signedRleFoldI64()
      print("Algoritmo (Signed Byte RLE Fold) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
