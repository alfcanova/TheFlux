#L ==============================================================================
#L WebAssembly 2.0 Opcode 0x26: table.set
#L Secao W3C 2.0: 5.4.5 Table | Assinatura: [i32, reftype] -> []
#L Algoritmo Complementar: Hot-Swap Strategy Table Router (Hash Probe Transform)
#L ==============================================================================

use Was2Intrinsics

program (Op0x26TableSet) {
      print("=== Opcode 0x26: table.set ===")
      was2TableFuncSet(1, 2)
      mut as int64: esp_dir = 50
      mut as int64: obt_dir = was2TableFuncCall(1, 7)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      #L Algoritmo: roteia chaves pares para funcao linear e impares para quadratica via table.set dinamico
      mut as int64: acc = 0; mut as int64: x = 1
      infinite { route { x > 4 ==> { break } _ ==> { mut as int64: kind = 1; route { (x % 2) == 1 ==> { kind = 2 } _ ==> {} }; was2TableFuncSet(0, kind); acc = acc + was2TableFuncCall(0, x); x = x + 1 } } }
      mut as int64: esp_alg = 44
      mut as int64: obt_alg = acc
      print("Algoritmo (Hot-Swap Strategy Router) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
