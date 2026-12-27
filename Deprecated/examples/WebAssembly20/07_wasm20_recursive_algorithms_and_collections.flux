#L ==============================================================================
#L WebAssembly 2.0 Showcase 07: Colecoes Dinamicas com Bulk Memory, Mapas e Recursao
#L Exercita realocacao 2x de listas via memory.copy, concatenacao UTF-8 via memory.copy,
#L inicializacao de strings via memory.init passivo, mapas/structs e recursao multi-valor.
#L ==============================================================================

use ListStdLib
use Was2Intrinsics

struct (PacketStat) {
      mut: .tag_name: string
      mut: .count: int64
      mut: .checksum: int64
}

function (collatzSteps) (as int64: n) as int64 {
      route {
            n <= 1 ==> { emit(nice, 0, "ok") }
            (n % 2) == 0 ==> { emit(nice, 1 + collatzSteps(n /i 2), "ok") }
            _ ==> { emit(nice, 1 + collatzSteps(n * 3 + 1), "ok") }
      }
}

program (Wasm20CollectionsAndRecursion) {
      print("=== WebAssembly 2.0: 07 Dynamic Collections & Recursion ===")

      #L 1. Crescimento dinamico de lista acima da capacidade inicial (8 -> 16 -> 32 via memory.copy!)
      mut as list of data: seq = []
      mut as int64: i = 1
      infinite {
            route {
                  i > 20 ==> { break }
                  _ ==> {
                        seq = ListStdLib::listPushBack(seq, collatzSteps(i))
                        i = i + 1
                  }
            }
      }

      mut as int64: total_steps = 0
      mut as int64: simd_acc = 0
      mut as int64: k = 1
      infinite {
            route {
                  k > ListStdLib::listLength(seq) ==> { break }
                  _ ==> {
                        mut as int64: v = seq[k] as int64
                        total_steps = total_steps + v
                        simd_acc = was2SimdI8AddSatS(simd_acc, v)
                        k = k + 1
                  }
            }
      }

      #L 2. Mapa associativo e Struct na arena linear 32-bit
      mut as map: meta = map{}
      meta["engine"] = "Wasm-2.0"
      meta["items"] = ListStdLib::listLength(seq)
      meta["collatz_sum"] = total_steps

      mut as PacketStat: st = PacketStat(
            .tag_name: "" + meta["engine"]
            .count: meta["items"] as int64
            .checksum: simd_acc
      )

      print("seq_len=" + st.count + " collatz_sum=" + meta["collatz_sum"] + " sat_acc=" + st.checksum + " tag=" + st.tag_name)
}
