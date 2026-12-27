#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x23: global.get
#L Secao W3C 1.0: 2.4.3 / 5.4.3 | Assinatura: [] -> [t]
#L Algoritmo Complementar: Global Seeded LCG Hash
#L ==============================================================================

use Was1Intrinsics

function (seededGlobalHash) (as int64: x) as int64 {
      mut as int64: seed = was1GlobalSpecConst()
      emit(nice, (x * 33) ^ seed, "ok")
}

program (Op0x23GlobalGet) {
      print("=== Opcode 0x23: global.get (Global Get) ===")
      mut as int64: esp_dir = 172
      mut as int64: obt_dir = was1GlobalSpecConst()
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 948
      mut as int64: obt_alg = seededGlobalHash(24)
      print("Algoritmo (Global Seeded Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
