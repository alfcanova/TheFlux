#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x42: i64.const
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [] -> [i64]
#L Algoritmo Complementar: FNV-1a 64-bit Constant Step
#L ==============================================================================

use Was1Intrinsics

function (fnv1aStepConst) (as int64: h, as int64: b) as int64 {
      mut as int64: prime = was1I64Const(1099511628211)
      emit(nice, (h ^ b) * prime, "ok")
}

program (Op0x42I64Const) {
      print("=== Opcode 0x42: i64.const (i64 Constant) ===")
      mut as int64: esp_dir = 14695981039346656037
      mut as int64: obt_dir = was1I64Const(14695981039346656037)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 10995116282110
      mut as int64: obt_alg = fnv1aStepConst(65, 75)
      print("Algoritmo (FNV-1a Hash Prime Step) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
