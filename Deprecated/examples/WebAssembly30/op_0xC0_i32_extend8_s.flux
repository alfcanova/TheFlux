#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xC0: i32.extend8_s
#L Secao W3C 2.0: 5.4.7 Numeric | Assinatura: [i32] -> [i32]
#L Algoritmo Complementar: Signed 8-bit Delta-Encoded Graph Weight Decoder (Path)
#L ==============================================================================

use Was2Intrinsics

program (Op0xC0I32Extend8S) {
      print("=== Opcode 0xC0: i32.extend8_s ===")
      mut as int64: esp_dir = -2
      mut as int64: obt_dir = was2I32Extend8S(254)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as list of data: deltas = [12, 246, 5, 251, 8]
      mut as int64: alt = 100; mut as int64: i = 1
      infinite { route { i > 5 ==> { break } _ ==> { alt = alt + was2I32Extend8S(deltas[i] as int64); i = i + 1 } } }
      mut as int64: esp_alg = 110
      mut as int64: obt_alg = alt
      print("Algoritmo (Signed 8-bit Path Elevation Delta) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
