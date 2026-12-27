#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x5A: i64.ge_u
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i64*] -> [i32]
#L Algoritmo Complementar: U64 Upper Bound Filter
#L ==============================================================================

use Was1Intrinsics

function (checkHighWatermark) (as int64: v, as int64: wm) as int64 {
      emit(nice, was1I64GeU(v, wm), "ok")
}

program (Op0x5AI64GeU) {
      print("=== Opcode 0x5A: i64.ge_u (i64 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I64GeU(-10, 500)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = checkHighWatermark(-2, 1000000)
      print("Algoritmo (U64 Upper Bound Filter) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
