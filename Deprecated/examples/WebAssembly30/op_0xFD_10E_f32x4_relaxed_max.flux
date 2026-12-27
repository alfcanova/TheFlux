#L ==============================================================================
#L WebAssembly 3.0 Opcode 0xFD 0x10E: f32x4.relaxed_max
#L Categoria: Relaxed SIMD W3C 3.0 | Algoritmo: Estagio Max de Rede & Envoltoria AABB (sort/path)
#L ==============================================================================

use Was3Intrinsics

program (Op0xFD10EF32Max) {
      print("=== Opcode 0xFD 0x10E: f32x4.relaxed_max ===")

      #L [1] Conferencia direta do opcode f32x4.relaxed_max
      mut as int64: _a = was3SimdLoadF32x4(0, 5.5, 1.25, -3.5, 8.0)
      mut as int64: _b = was3SimdLoadF32x4(1, 2.5, 4.75, -1.5, 6.25)
      mut as int64: _d = was3RelF32x4Max(2, 0, 1)
      mut as float64: obt_dir = was3SimdGetF32(2, 0) + was3SimdGetF32(2, 1) + was3SimdGetF32(2, 2) + was3SimdGetF32(2, 3)
      mut as float64: esp_dir = 16.75
      mut as string: ok_dir = "false"
      route { obt_dir == esp_dir ==> { ok_dir = "true" } _ ==> {} }
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + ok_dir)

      #L [2] Algoritmo complementar: Estagio Max de Rede & Envoltoria AABB (sort/path)
      mut as float64: mx = was3SimdGetF32(2, 0)
      mut as int64: i = 1
      infinite { route { i >= 4 ==> { break } _ ==> { mut as float64: cv = was3SimdGetF32(2, i); route { cv > mx ==> { mx = cv } _ ==> {} }; i = i + 1 } } }
      mut as float64: obt_alg = mx
      mut as float64: esp_alg = 8.0
      mut as string: ok_alg = "false"
      route { obt_alg == esp_alg ==> { ok_alg = "true" } _ ==> {} }
      print("Algoritmo (AABB Bound Max) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + ok_alg)
}
