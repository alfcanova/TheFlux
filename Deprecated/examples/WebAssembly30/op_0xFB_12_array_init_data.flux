#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x12: array.init_data
#L Categoria: Wasm GC W3C 3.0 | Algoritmo: Carregamento em Bloco de Tabela S-Box & Hash Stream (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB12ArrayInitData) {
      print("=== Opcode 0xFB 0x12: array.init_data ===")

      #L [1] Conferencia direta do opcode array.init_data
      mut as int64: a = was3GcArrNewDefault(0, 6)
      mut as int64: _id = was3GcArrInitData(a, 1, 2, 4)
      mut as int64: obt_dir = was3GcArrGetU(a, 0) + was3GcArrGetU(a, 1) + was3GcArrGetU(a, 4)
      mut as int64: esp_dir = 90
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Carregamento em Bloco de Tabela S-Box & Hash Stream (hash)
      mut as int64: sbox = was3GcArrNewDefault(0, 16)
      mut as int64: _ld = was3GcArrInitData(sbox, 0, 0, 16)
      mut as int64: acc = 0
      mut as int64: i = 0
      infinite {
            route {
                  i >= 16 ==> { break }
                  _ ==> {
                        acc = (acc * 17 + (was3GcArrGetU(sbox, i) ^ i)) % 1000000007
                        i = i + 1
                  }
            }
      }
      mut as int64: obt_alg = acc
      mut as int64: esp_alg = 805446872
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (S-Box Data Init Hash) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
