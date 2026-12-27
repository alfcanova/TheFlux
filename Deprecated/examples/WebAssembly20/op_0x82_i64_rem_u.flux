#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x82: i64.rem_u
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Unsigned 64-bit Modulo Hash
#L ==============================================================================

use Was1Intrinsics

function (bucketU64) (as int64: key) as int64 {
      emit(nice, was1I64RemU(key, 97), "ok")
}

program (Op0x82I64RemU) {
      print("=== Opcode 0x82: i64.rem_u (Integer ALU) ===")
      mut as int64: esp_dir = 6
      mut as int64: obt_dir = was1I64RemU((-100), 10)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 60
      mut as int64: obt_alg = bucketU64((-1))
      print("Algoritmo (Unsigned 64-bit Modulo Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
