#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x79: i64.clz
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: 64-bit MSB Floor Log2
#L ==============================================================================

use Was1Intrinsics

function (floorLog2I64) (as int64: x) as int64 {
      emit(nice, 63 - was1I64Clz(x), "ok")
}

program (Op0x79I64Clz) {
      print("=== Opcode 0x79: i64.clz (Integer ALU) ===")
      mut as int64: esp_dir = 15
      mut as int64: obt_dir = was1I64Clz((1 << 48) | (7 << 12))
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 40
      mut as int64: obt_alg = floorLog2I64(1 << 40)
      print("Algoritmo (64-bit MSB Floor Log2) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
