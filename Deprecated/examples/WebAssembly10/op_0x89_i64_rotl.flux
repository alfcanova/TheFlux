#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x89: i64.rotl
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: SipHash-2-4 Rotation
#L ==============================================================================

use Was1Intrinsics

function (sipRotl64) (as int64: v, as int64: k) as int64 {
      emit(nice, was1I64Xor(was1I64Rotl(v, 13), k), "ok")
}

program (Op0x89I64Rotl) {
      print("=== Opcode 0x89: i64.rotl (Integer ALU) ===")
      mut as int64: esp_dir = 217304205466534146
      mut as int64: obt_dir = was1I64Rotl(72623859790382856, 16)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 8199
      mut as int64: obt_alg = sipRotl64(1, 7)
      print("Algoritmo (SipHash-2-4 Rotation) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
