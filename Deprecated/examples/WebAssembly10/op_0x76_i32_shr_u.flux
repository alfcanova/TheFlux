#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x76: i32.shr_u
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Unsigned Base-16 Nibble Sum
#L ==============================================================================

use Was1Intrinsics

function (nibbleSum32) (as int64: x) as int64 {
      mut as int64: s = 0
      mut as int64: u = x
      mut as int64: k = 0
      infinite { route { k >= 8 ==> { break } _ ==> { s = s + was1I32And(u, 15); u = was1I32ShrU(u, 4); k = k + 1 } } }
      emit(nice, s, "ok")
}

program (Op0x76I32ShrU) {
      print("=== Opcode 0x76: i32.shr_u (Integer ALU) ===")
      mut as int64: esp_dir = 2147483647
      mut as int64: obt_dir = was1I32ShrU(-1, 1)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 36
      mut as int64: obt_alg = nibbleSum32(305419896)
      print("Algoritmo (Unsigned Base-16 Nibble Sum) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
