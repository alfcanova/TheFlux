#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFB 0x1A: any.convert_extern
#L Categoria: Wasm GC Interop W3C 3.0 | Algoritmo: Internalizacao de Chaves Externas para Tabela Hash GC (hash)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFB1AAnyConvertExtern) {
      print("=== Opcode 0xFB 0x1A: any.convert_extern ===")

      #L [1] Conferencia direta do opcode any.convert_extern
      mut as int64: ext = was3GcAnyToExtern(was3GcRefI31(512))
      mut as int64: any_h = was3GcExternToAny(ext)
      mut as int64: obt_dir = was3GcI31GetS(any_h)
      mut as int64: esp_dir = 512
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Internalizacao de Chaves Externas para Tabela Hash GC (hash)
      mut as int64: e1 = was3GcAnyToExtern(was3GcRefI31(107))
      mut as int64: e2 = was3GcAnyToExtern(was3GcRefI31(213))
      mut as int64: a1 = was3GcExternToAny(e1)
      mut as int64: a2 = was3GcExternToAny(e2)
      mut as int64: htbl = was3GcArrNewDefault(3, 8)
      mut as int64: k1 = was3GcI31GetS(a1) % 8
      mut as int64: k2 = was3GcI31GetS(a2) % 8
      mut as int64: _s1 = was3GcArrSet(htbl, k1, a1)
      mut as int64: _s2 = was3GcArrSet(htbl, k2, a2)
      mut as int64: obt_alg = was3GcI31GetS(was3GcArrGet(htbl, k1)) + was3GcI31GetS(was3GcArrGet(htbl, k2))
      mut as int64: esp_alg = 320
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (Extern-to-Any Hash Bridge) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
