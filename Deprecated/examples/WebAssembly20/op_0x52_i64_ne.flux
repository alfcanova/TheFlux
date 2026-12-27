#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x52: i64.ne
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i64*] -> [i32]
#L Algoritmo Complementar: Hash Collision Detector
#L ==============================================================================

use Was1Intrinsics

function (distinctPairCheck64) (as int64: h1, as int64: h2) as int64 {
      emit(nice, was1I64Ne(h1, h2), "ok")
}

program (Op0x52I64Ne) {
      print("=== Opcode 0x52: i64.ne (i64 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I64Ne(100, 200)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = distinctPairCheck64(1000000000001, 1000000000002)
      print("Algoritmo (Hash Collision Detector) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
