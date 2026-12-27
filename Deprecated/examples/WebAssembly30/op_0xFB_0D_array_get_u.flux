#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x0D: array.get_u
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Hash Polinomial Rolling em Array Byte GC Unsigned (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB0DArrayGetU) {
      print("=== Opcode 0xFB 0x0D: array.get_u ===")

      #L [1] Conferencia direta do opcode array.get_u
      mut as int64: a = was3GcArrNewData(0, 8, 4)
      mut as int64: obt_dir = was3GcArrGetU(a, 0) + was3GcArrGetU(a, 2)
      mut as int64: esp_dir = 383
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Hash Polinomial Rolling em Array Byte GC Unsigned (hash)
      mut as int64: bs = was3GcArrNewData(0, 8, 8)
      mut as int64: acc = 0
      mut as int64: i = 0
      infinite {
            route {
                  i >= 8 ==> { break }
                  _ ==> {
                        acc = (acc * 131 + was3GcArrGetU(bs, i)) % 1000000007
                        i = i + 1
                  }
            }
      }
      mut as int64: obt_alg = acc
      mut as int64: esp_alg = 910999832
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Rolling Hash Unsigned Bytes) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
