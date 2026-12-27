#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xFC 0x10: table.size
#L Secao W3C 2.0: 5.4.8 Bulk Table | Assinatura: [] -> [i32]
#L Algoritmo Complementar: Modulo-Table Hash Bucket Bounds Dispatcher (Hash)
#L ==============================================================================

use Was2Intrinsics

program (Op0xFC10TableSize) {
      print("=== Opcode 0xFC 0x10: table.size ===")
      mut as int64: sz = was2TableFuncSize()
      print("Direto    | Esperado: 8 | Obtido: " + sz + " | Confere: " + (sz == 8))
      was2TableFuncFill(0, 4, 1); was2TableFuncFill(4, 4, 2)
      mut as int64: bucket = (45 % sz)
      mut as int64: obt_alg = was2TableFuncCall(bucket, 5)
      print("Algoritmo (Modulo Table-Size Hash Dispatch) | Esperado: 26 | Obtido: " + obt_alg + " | Confere: " + (obt_alg == 26))
}
