#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xC1: i32.extend16_s
#L Secao W3C 2.0: 5.4.7 Numeric | Assinatura: [i32] -> [i32]
#L Algoritmo Complementar: Signed 16-bit PCM Frame Energy Filter
#L ==============================================================================

use Was2Intrinsics

program (Op0xC1I32Extend16S) {
      print("=== Opcode 0xC1: i32.extend16_s ===")
      mut as int64: esp_dir = -36
      mut as int64: obt_dir = was2I32Extend16S(65500)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as list of data: pcm = [120, 65436, 80, 65500]
      mut as int64: sum_s = 0; mut as int64: i = 1
      infinite { route { i > 4 ==> { break } _ ==> { sum_s = sum_s + was2I32Extend16S(pcm[i] as int64); i = i + 1 } } }
      mut as int64: esp_alg = 64
      mut as int64: obt_alg = sum_s
      print("Algoritmo (16-bit Signed PCM Accumulator) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
