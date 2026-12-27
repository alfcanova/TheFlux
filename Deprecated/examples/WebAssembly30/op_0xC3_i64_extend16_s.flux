#L ==============================================================================
#L WebAssembly 2.0 Opcode 0xC3: i64.extend16_s
#L Secao W3C 2.0: 5.4.7 Numeric | Assinatura: [i64] -> [i64]
#L Algoritmo Complementar: 16-bit Signed Run-Length Path Integrator
#L ==============================================================================

use Was2Intrinsics

program (Op0xC3I64Extend16S) {
      print("=== Opcode 0xC3: i64.extend16_s ===")
      mut as int64: esp_dir = -36
      mut as int64: obt_dir = was2I64Extend16S(65500)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as list of data: segs = [500, 65236, 120, 65516]
      mut as int64: pos = 0; mut as int64: i = 1
      infinite { route { i > 4 ==> { break } _ ==> { pos = pos + was2I64Extend16S(segs[i] as int64); i = i + 1 } } }
      mut as int64: esp_alg = 300
      mut as int64: obt_alg = pos
      print("Algoritmo (16-bit Contour Path Integrator) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
