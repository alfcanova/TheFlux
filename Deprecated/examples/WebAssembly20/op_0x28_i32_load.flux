#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x28: i32.load
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: Linear Probing Hash Lookup
#L ==============================================================================

use Was1Intrinsics

function (hashProbeI32) (as int64: k0, as int64: k1, as int64: target) as int64 {
      was1MemStore32I32(16, k0)
      was1MemStore32I32(20, k1)
      mut as int64: idx = target % 2
      mut as int64: i = 0
      infinite {
            route {
                  i >= 2 ==> { emit(nice, -1, "ok") }
                  _ ==> {
                        mut as int64: slot = (idx + i) % 2
                        mut as int64: v = was1MemLoad32I32(16 + slot * 4)
                        route { v == target ==> { emit(nice, slot, "ok") } _ ==> { i = i + 1 } }
                  }
            }
      }
}

program (Op0x28I32Load) {
      print("=== Opcode 0x28: i32.load (Linear Memory) ===")
      was1MemStore32I32(0, 123456)
      mut as int64: esp_dir = 123456
      mut as int64: obt_dir = was1MemLoad32I32(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1
      mut as int64: obt_alg = hashProbeI32(41, 77, 77)
      print("Algoritmo (Linear Probing Hash Lookup) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
