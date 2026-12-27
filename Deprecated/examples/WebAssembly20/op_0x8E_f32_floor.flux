#L ==============================================================================
#L WebAssembly 1.0 Opcode 0x8E: f32.floor
#L Secao W3C 1.0: 2.4.1 / 4.3.2 / 5.4.5 | Assinatura: [f32*] -> [f32]
#L Algoritmo Complementar: Grid Tile Quantization f32
#L ==============================================================================

use Was1Intrinsics

function (tileIdxF32) (as float64: p) as float64 { emit(nice, was1F32Floor(p), "ok") }

program (Op0x8EF32Floor) {
      print("=== Opcode 0x8E: f32.floor (IEEE-754 Float) ===")
      mut as float64: esp_dir = -4.0
      mut as float64: obt_dir = was1F32Floor(-3.25)
      print("Direto    | Esperado: " + esp_dir + " | Obtido: " + obt_dir + " | Confere: " + (obt_dir == esp_dir))
      mut as float64: esp_alg = 4.0
      mut as float64: obt_alg = tileIdxF32(4.875)
      print("Algoritmo (Grid Tile Quantization f32) | Esperado: " + esp_alg + " | Obtido: " + obt_alg + " | Confere: " + (obt_alg == esp_alg))
}
