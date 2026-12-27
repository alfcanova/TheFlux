#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x4B: i32.gt_u
#L Secao W3C 1.0: 2.4.1 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Unsigned Hash Checksum Max
#L ==============================================================================

use Was1Intrinsics

function (isU32Higher) (as int64: a, as int64: b) as int64 {
      route { was1I32GtU(a, b) == 1 ==> { emit(nice, 1, "ok") } _ ==> { emit(nice, 0, "ok") } }
}

program (Op0x4BI32GtU) {
      print("=== Opcode 0x4B: i32.gt_u (i32 Comparison) ===")
      mut as int64: esp_dir = 1
      mut as int64: obt_dir = was1I32GtU(-1, 5)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = isU32Higher(4000000000, 1000000)
      print("Algoritmo (Unsigned Hash Checksum Max) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
