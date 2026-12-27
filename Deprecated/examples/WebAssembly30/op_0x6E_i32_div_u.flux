#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x6E: i32.div_u
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i32*] -> [i32]
#L Algoritmo Complementar: Unsigned Bucket Stride
#L ==============================================================================

use Was1Intrinsics

function (countChunksU32) (as int64: total_bytes, as int64: blk) as int64 {
      emit(nice, was1I32DivU(was1I32Add(total_bytes, blk - 1), blk), "ok")
}

program (Op0x6EI32DivU) {
      print("=== Opcode 0x6E: i32.div_u (Integer ALU) ===")
      mut as int64: esp_dir = 4000000
      mut as int64: obt_dir = was1I32DivU(4000000000, 1000)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 2929688
      mut as int64: obt_alg = countChunksU32(3000000000, 1024)
      print("Algoritmo (Unsigned Bucket Stride) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
