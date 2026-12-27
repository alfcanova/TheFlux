#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x3E: i64.store32
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Bucket Entry Commit 32-bit
#L ==============================================================================

use Was1Intrinsics

function (hashBucketStore32) () as int64 {
      was1MemStore32(16, 102030)
      was1MemStore32(20, 405060)
      emit(nice, was1MemLoad32U(16) + was1MemLoad32U(20), "ok")
}

program (Op0x3EI64Store32) {
      print("=== Opcode 0x3E: i64.store32 (Linear Memory) ===")
      mut as int64: esp_dir = 4500000
      mut as int64: obt_dir = was1MemStore32(0, 500000) * 1000000 + was1MemLoad32U(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 507090
      mut as int64: obt_alg = hashBucketStore32()
      print("Algoritmo (Bucket Entry Commit 32-bit) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
