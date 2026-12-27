#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x86: i64.shl
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Packed (u,v) Graph Key
#L ==============================================================================

use Was1Intrinsics

function (packEdgeKey64) (as int64: u, as int64: v) as int64 {
      emit(nice, was1I64Or(was1I64Shl(u, 32), v), "ok")
}

program (Op0x86I64Shl) {
      print("=== Opcode 0x86: i64.shl (Integer ALU) ===")
      mut as int64: esp_dir = 481036337152
      mut as int64: obt_dir = was1I64Shl(7, 36)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 73014444074
      mut as int64: obt_alg = packEdgeKey64(17, 42)
      print("Algoritmo (Packed (u,v) Graph Key) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
