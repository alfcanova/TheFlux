#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x71: i32.and
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Bitmask Filter / Power2 Mod
#L ==============================================================================

use Was1Intrinsics

function (modPow2And) (as int64: x, as int64: pow2_sz) as int64 {
      emit(nice, was1I32And(x, pow2_sz - 1), "ok")
}

program (Op0x71I32And) {
      print("=== Opcode 0x71: i32.and (Integer ALU) ===")
      mut as int64: esp_dir = 160
      mut as int64: obt_dir = was1I32And(240, 170)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 5
      mut as int64: obt_alg = modPow2And(1029, 64)
      print("Algoritmo (Bitmask Filter / Power2 Mod) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
