#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x0C: br
#L Secao W3C 1.0: 2.4.5 / 5.4.1 | Assinatura: [t*] -> [unreachable]
#L Algoritmo Complementar: Shortest-Path Relaxation
#L ==============================================================================

use Was1Intrinsics

function (relaxShortcutEdge) (as int64: cur_dist, as int64: cand_dist) as int64 {
      route {
            cand_dist < cur_dist ==> { emit(nice, was1BlockBrJump(cand_dist, cur_dist), "ok") }
            _ ==> { emit(nice, was1BlockBrJump(cur_dist, cand_dist), "ok") }
      }
}

program (Op0x0CBr) {
      print("=== Opcode 0x0C: br (Unconditional Branch) ===")
      mut as int64: esp_dir = 77
      mut as int64: obt_dir = was1BlockBrJump(77, 999)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as int64: esp_alg = 18
      mut as int64: obt_alg = relaxShortcutEdge(25, 18)
      print("Algoritmo (Shortest-Path Relaxation Step) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
