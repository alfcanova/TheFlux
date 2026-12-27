#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x7A: i64.ctz
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [i64*] -> [i64]
#L Algoritmo Complementar: Bitboard Piece Enumeration
#L ==============================================================================

use Was1Intrinsics

function (countTwoBitPos64) (as int64: bb) as int64 {
      mut as int64: p1 = was1I64Ctz(bb)
      mut as int64: p2 = was1I64Ctz(bb & (bb - 1))
      emit(nice, p1 + p2, "ok")
}

program (Op0x7AI64Ctz) {
      print("=== Opcode 0x7A: i64.ctz (Integer ALU) ===")
      mut as int64: esp_dir = 12
      mut as int64: obt_dir = was1I64Ctz((1 << 48) | (7 << 12))
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 46
      mut as int64: obt_alg = countTwoBitPos64((1 << 5) | (1 << 41))
      print("Algoritmo (Bitboard Piece Enumeration) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
