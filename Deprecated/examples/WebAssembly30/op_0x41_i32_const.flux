#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x41: i32.const
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [] -> [i32]
#L Algoritmo Complementar: CRC-32 Polynomial Seed Step
#L ==============================================================================

use Was1Intrinsics

function (crcXorStep32) (as int64: acc, as int64: bit) as int64 {
      mut as int64: poly = was1I32Const(-306674912)
      mut as int64: shifted = was1I32ShrU(acc, 1)
      route { bit != 0 ==> { emit(nice, was1I32Xor(shifted, poly), "ok") } _ ==> { emit(nice, shifted, "ok") } }
}

program (Op0x41I32Const) {
      print("=== Opcode 0x41: i32.const (i32 Constant) ===")
      mut as int64: esp_dir = 305419896
      mut as int64: obt_dir = was1I32Const(305419896)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = -306674912
      mut as int64: obt_alg = crcXorStep32(1, 1)
      print("Algoritmo (CRC-32 Polynomial Constant) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
