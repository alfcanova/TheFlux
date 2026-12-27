#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x75: i32.shr_s
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Arithmetic Midpoint & Sign Mask
#L ==============================================================================

use Was1Intrinsics

function (absBranchless32) (as int64: x) as int64 {
      mut as int64: mask = was1I32ShrS(x, 31)
      emit(nice, was1I32Sub(was1I32Xor(x, mask), mask), "ok")
}

program (Op0x75I32ShrS) {
      print("=== Opcode 0x75: i32.shr_s (Integer ALU) ===")
      mut as int64: esp_dir = -8
      mut as int64: obt_dir = was1I32ShrS(-64, 3)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 12345
      mut as int64: obt_alg = absBranchless32(-12345)
      print("Algoritmo (Arithmetic Midpoint & Sign Mask) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
