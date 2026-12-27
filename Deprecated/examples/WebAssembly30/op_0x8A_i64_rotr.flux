#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x8A: i64.rotr
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: SHA-512 Sigma Rotation
#L ==============================================================================

use Was1Intrinsics

function (sha512RotrStep) (as int64: x) as int64 {
      emit(nice, was1I64Xor(was1I64Rotr(x, 28), was1I64Rotr(x, 34)), "ok")
}

program (Op0x8AI64Rotr) {
      print("=== Opcode 0x8A: i64.rotr (Integer ALU) ===")
      mut as int64: esp_dir = 506656066231338246
      mut as int64: obt_dir = was1I64Rotr(72623859790382856, 16)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 4160
      mut as int64: obt_alg = sha512RotrStep(1 << 40)
      print("Algoritmo (SHA-512 Sigma Rotation) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
