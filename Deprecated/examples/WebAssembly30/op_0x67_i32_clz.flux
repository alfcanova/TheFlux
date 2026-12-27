#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x67: i32.clz
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Bit-Floor NextPow2 Hash Sizing
#L ==============================================================================

use Was1Intrinsics

function (nextPow2Clz) (as int64: n) as int64 {
      route { n <= 1 ==> { emit(nice, 1, "ok") } _ ==> { emit(nice, 1 << (32 - was1I32Clz(n - 1)), "ok") } }
}

program (Op0x67I32Clz) {
      print("=== Opcode 0x67: i32.clz (Integer ALU) ===")
      mut as int64: esp_dir = 12
      mut as int64: obt_dir = was1I32Clz(983040)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1024
      mut as int64: obt_alg = nextPow2Clz(600)
      print("Algoritmo (Bit-Floor NextPow2 Hash Sizing) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
