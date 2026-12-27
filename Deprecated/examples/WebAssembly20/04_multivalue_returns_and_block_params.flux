#L ==============================================================================
#L WebAssembly 2.0 Showcase 04: Multi-Value Returns & Block/Loop Parameters
#L Exercita:
#L   - Funcoes Wasm 2.0 com multiplos retornos: (param i64 i64) (result i64 i64)
#L   - Blocos com entradas na pilha: block (type $PairCombineBlkSig) [i64 i64] -> [i64]
#L   - Loops com multiplos parametros na pilha: loop (param i64 i64 i64) (result i64)
#L   - Funcoes .flux compiladas para (result i32 i32) com short-circuit '?'
#L ==============================================================================

use Was2Intrinsics

function (safeRatioStep) (as int64: num, as int64: den) as int64 {
      mut as int64: q = (num /i den) ? {
            ==> emit(fail, 0, "zero_denominator")
            ==> emit(nice, q + 5, "step_ok")
      }
}

function (pipelineMultiVal) (as int64: x, as int64: y) as int64 {
      mut as int64: s1 = safeRatioStep(x, y) ? {
            ==> emit(fail, 0, s1.msg)
            ==> {
                  mut as int64: packed = was2MultiValDivModPack(s1 * 17, 6)
                  emit(nice, packed, "pipeline_ok")
            }
      }
}

program (Wasm20MultiValueShowcase) {
      print("=== WebAssembly 2.0: 04 Multi-Value Returns & Block Params ===")

      #L 1. Retorno duplo (quociente, resto) consumido diretamente por block multi-parametro
      mut as int64: dm1 = was2MultiValDivModPack(127, 10)
      mut as int64: dm2 = was2MultiValDivModPack(999, 37)
      print("divmod_pack(127,10)=" + dm1 + " | divmod_pack(999,37)=" + dm2)

      #L 2. Fibonacci iterativo via loop (param i64 i64 i64) (result i64) sem variaveis mutaveis externas
      mut as int64: f10 = was2MultiValLoopFib(10)
      mut as int64: f20 = was2MultiValLoopFib(20)
      print("loop_mv_fib(10)=" + f10 + " | loop_mv_fib(20)=" + f20)

      #L 3. Pipeline de funcoes .flux compiladas com retorno multi-valor (sta_ok: i32, payload: i32)
      mut as int64: ok_r = pipelineMultiVal(84, 7)
      mut as int64: bad_r = pipelineMultiVal(84, 0)
      print("pipeline(84,7) -> " + ok_r.sta + ":" + ok_r.val + ":" + ok_r.msg)
      print("pipeline(84,0) -> " + bad_r.sta + ":" + bad_r.msg)
}
