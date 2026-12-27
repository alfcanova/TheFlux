#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x87: i64.shr_s
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Arithmetic Midpoint & Sign
#L ==============================================================================

use Was1Intrinsics

function (signExtendCheck64) (as int64: x) as int64 {
      emit(nice, was1I64ShrS(x, 60), "ok")
}

program (Op0x87I64ShrS) {
      print("=== Opcode 0x87: i64.shr_s (Integer ALU) ===")
      mut as int64: esp_dir = -32
      mut as int64: obt_dir = was1I64ShrS(-1024, 5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = -4
      mut as int64: obt_alg = signExtendCheck64((-1) << 62)
      print("Algoritmo (Arithmetic Midpoint & Sign) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
