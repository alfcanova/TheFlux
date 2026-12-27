#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x35: i64.load32_u
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: U32 Bucket Modulo Lookup
#L ==============================================================================

use Was1Intrinsics

function (hashBucket32U) () as int64 {
      was1MemStore32(16, 4000000000)
      emit(nice, was1MemLoad32U(16) % 1009, "ok")
}

program (Op0x35I64Load32U) {
      print("=== Opcode 0x35: i64.load32_u (Linear Memory) ===")
      was1MemStore32(0, 3000000000)
      mut as int64: esp_dir = 3000000000
      mut as int64: obt_dir = was1MemLoad32U(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 111
      mut as int64: obt_alg = hashBucket32U()
      print("Algoritmo (U32 Bucket Modulo Lookup) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
