#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x36: i32.store
#L Secao W3C 1.0: 2.4.4 / 5.4.4 | Assinatura: memarg off=8192
#L Algoritmo Complementar: In-Place Selection Sort 32-bit
#L ==============================================================================

use Was1Intrinsics

function (sort3MemI32) () as int64 {
      was1MemStore32I32(16, 30)
      was1MemStore32I32(20, 10)
      was1MemStore32I32(24, 20)
      mut as int64: i = 0
      infinite {
            route {
                  i >= 2 ==> { break }
                  _ ==> {
                        mut as int64: j = i + 1
                        infinite {
                              route {
                                    j >= 3 ==> { break }
                                    _ ==> {
                                          mut as int64: vi = was1MemLoad32I32(16 + i * 4)
                                          mut as int64: vj = was1MemLoad32I32(16 + j * 4)
                                          route {
                                                vj < vi ==> {
                                                      was1MemStore32I32(16 + i * 4, vj)
                                                      was1MemStore32I32(16 + j * 4, vi)
                                                }
                                                _ ==> {}
                                          }
                                          j = j + 1
                                    }
                              }
                        }
                        i = i + 1
                  }
            }
      }
      emit(nice, was1MemLoad32I32(16) * 100 + was1MemLoad32I32(20) * 10 + was1MemLoad32I32(24) /i 10, "ok")
}

program (Op0x36I32Store) {
      print("=== Opcode 0x36: i32.store (Linear Memory) ===")
      mut as int64: esp_dir = 4999
      mut as int64: obt_dir = was1MemStore32I32(0, 999) * 1000 + was1MemLoad32I32(0)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 1203
      mut as int64: obt_alg = sort3MemI32()
      print("Algoritmo (In-Place Selection Sort 32-bit) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
