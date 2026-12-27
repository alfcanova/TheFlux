#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x6F: i32.rem_s
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Euclid Signed GCD
#L ==============================================================================

use Was1Intrinsics

function (gcdSigned32) (as int64: a, as int64: b) as int64 {
      mut as int64: x = a
      mut as int64: y = b
      infinite { route { y == 0 ==> { break } _ ==> { mut as int64: r = was1I32RemS(x, y); x = y; y = r } } }
      emit(nice, x, "ok")
}

program (Op0x6FI32RemS) {
      print("=== Opcode 0x6F: i32.rem_s (Integer ALU) ===")
      mut as int64: esp_dir = -2
      mut as int64: obt_dir = was1I32RemS(-47, 5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 21
      mut as int64: obt_alg = gcdSigned32(252, 105)
      print("Algoritmo (Euclid Signed GCD) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
