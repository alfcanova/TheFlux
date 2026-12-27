#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x81: i64.rem_s
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Euclid 64-bit GCD
#L ==============================================================================

use Was1Intrinsics

function (gcd64) (as int64: a, as int64: b) as int64 {
      mut as int64: x = a
      mut as int64: y = b
      infinite { route { y == 0 ==> { break } _ ==> { mut as int64: r = was1I64RemS(x, y); x = y; y = r } } }
      emit(nice, x, "ok")
}

program (Op0x81I64RemS) {
      print("=== Opcode 0x81: i64.rem_s (Integer ALU) ===")
      mut as int64: esp_dir = -7
      mut as int64: obt_dir = was1I64RemS(-9999999997, 10)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 21000000
      mut as int64: obt_alg = gcd64(4620000000, 1071000000)
      print("Algoritmo (Euclid 64-bit GCD) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
