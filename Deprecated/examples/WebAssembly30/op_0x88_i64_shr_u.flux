#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x88: i64.shr_u
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Unpack High-32 Hash Key
#L ==============================================================================

use Was1Intrinsics

function (unpackHigh32) (as int64: edge_key) as int64 {
      emit(nice, was1I64ShrU(edge_key, 32), "ok")
}

program (Op0x88I64ShrU) {
      print("=== Opcode 0x88: i64.shr_u (Integer ALU) ===")
      mut as int64: esp_dir = 15
      mut as int64: obt_dir = was1I64ShrU((-1), 60)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 17
      mut as int64: obt_alg = unpackHigh32(73014444074)
      print("Algoritmo (Unpack High-32 Hash Key) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
