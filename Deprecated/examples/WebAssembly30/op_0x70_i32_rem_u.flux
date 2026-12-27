#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x70: i32.rem_u
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Unsigned Hash Ring Index
#L ==============================================================================

use Was1Intrinsics

function (hashSlotU32) (as int64: key, as int64: buckets) as int64 {
      emit(nice, was1I32RemU(key, buckets), "ok")
}

program (Op0x70I32RemU) {
      print("=== Opcode 0x70: i32.rem_u (Integer ALU) ===")
      mut as int64: esp_dir = 7
      mut as int64: obt_dir = was1I32RemU(4000000007, 1000)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 787
      mut as int64: obt_alg = hashSlotU32(3500000019, 1024)
      print("Algoritmo (Unsigned Hash Ring Index) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
