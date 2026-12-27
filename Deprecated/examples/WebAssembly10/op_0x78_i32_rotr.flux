#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x78: i32.rotr
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: SHA/ARX Word Rotation Hash
#L ==============================================================================

use Was1Intrinsics

function (arxRotrStep) (as int64: a, as int64: b) as int64 {
      emit(nice, was1I32Xor(was1I32Rotr(a, 7), was1I32Rotr(b, 13)), "ok")
}

program (Op0x78I32Rotr) {
      print("=== Opcode 0x78: i32.rotr (Integer ALU) ===")
      mut as int64: esp_dir = 2014458966
      mut as int64: obt_dir = was1I32Rotr(305419896, 8)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 3
      mut as int64: obt_alg = arxRotrStep(256, 8192)
      print("Algoritmo (SHA/ARX Word Rotation Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
