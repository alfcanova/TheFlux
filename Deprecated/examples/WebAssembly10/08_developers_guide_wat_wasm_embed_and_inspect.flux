#L ==============================================================================
#L WebAssembly 1.0 Showcase 08: Integracao Completa W3C Release 1.0 & Dev Guide
#L Une em um unico pipeline deterministico todos os pilares normativos do WA 1.0:
#L   1) Active Data Segment ("WASM-1.0") + Memoria Linear Unica 32-bit + memory.grow
#L   2) ALU Inteira i32/i64 (rotl, popcnt, clz, div_u) em checksum de pacote
#L   3) IEEE 754-2019 f32/f64 (sqrt, demote/promote, nearest, copysign, trunc_f64_s)
#L   4) Tabela Unica funcref (0x70) + Despacho Polimorfico Seguro call_indirect
#L   5) Controle Estruturado br_table (0x0E) + select Branchless (0x1B)
#L   6) Secao Start (start $rt_boot_init) + Globais Mutaveis Wasm 1.0
#L   7) Propagacao de erros (sta/msg) sobre ABI MVP Single-Result
#L ==============================================================================

use Was1Intrinsics

function (computeTelemetry10) (as int64: raw_a, as int64: raw_b, as float64: scale) as int64 {
      route {
            scale <= 0.0 ==> { emit(fail, 0, "invalid_scale") }
            _ ==> {
                  mut as int64: rot = was1I32Rotl(raw_a, 4)
                  mut as int64: pop = was1I32Popcnt(raw_b)
                  mut as float64: mag = was1F64Sqrt((rot & 65535) + pop * 16.0)
                  mut as float64: f32_q = was1F32DemotePromote(mag * scale)
                  mut as float64: rnd = was1F64Nearest(was1F64Copysign(f32_q, 1.0))
                  emit(nice, was1I64TruncF64S(rnd), "telemetry_ok")
            }
      }
}

program (Wasm10FullDevelopersGuideIntegration) {
      print("=== WebAssembly 1.0: 08 Full W3C 1.0 Integration ===")

      #L Memoria: paginas iniciais, grow +1
      mut as int64: p_init = was1MemPages()
      mut as int64: p_prev = was1MemGrowPages(1)
      mut as int64: p_now = was1MemPages()

      #L 1. Assinatura do segmento ativo "WASM-1.0" ('W'=87, '1'=49, '0'=48) e cabecalho 32-bit na memoria
      mut as int64: b_w = was1ReadActiveBannerByte(0)
      mut as int64: b_1 = was1ReadActiveBannerByte(5)
      mut as int64: b_0 = was1ReadActiveBannerByte(7)
      was1MemStore32(512, 305419896)
      was1MemStore16(516, 65296)
      mut as int64: hdr32 = was1MemLoad32U(512)
      mut as int64: tag16 = was1MemLoad16S(516)

      #L 2. Telemetria IEEE-754 + checksum ALU
      mut as int64: tel = computeTelemetry10(hdr32, b_w + b_1 + b_0, 1.25)
      mut as int64: csum = was1I64DivU(hdr32 + was1I64Clz(tel), 8) + tag16

      #L 3. call_indirect + br_table + select + globais + start
      mut as int64: disp = was1CallIndirectOp(1, tel)
      mut as int64: cls = was1BrTableClassify(2)
      mut as int64: pick = was1SelectI64(disp + cls, 0, b_w - 86)
      mut as int64: boot = was1StartBootMagic()
      mut as int64: gcnt = was1GlobalCounterAdd(7)

      print("pages=" + p_init + "->" + p_now + "(prev=" + p_prev + ") | boot_g=" + (boot + gcnt))
      print("banner=" + b_w + "," + b_1 + "," + b_0 + " | hdr32=" + hdr32 + " | tag16=" + tag16)
      print("checksum=" + csum + " | telemetry=" + tel + " | routed=" + pick)

      #L 4. Caminho de erro (escala invalida) propagado via sta/msg
      mut as int64: bad = computeTelemetry10(hdr32, 3, -1.0)
      print("bad_scale=" + bad.sta + ":" + bad.msg + " | g_final=" + was1GlobalCounterGet())
}
