#L ==============================================================================
#L WebAssembly 2.0 Showcase 03: Bulk Memory Operations & Passive Data Segments
#L Opcodes 0xFC 8..11 + Secao 12 (DataCount):
#L   memory.init 1, data.drop 1, memory.fill, memory.copy (sobreposicao memmove)
#L ==============================================================================

use Was2Intrinsics

function (readAsciiChecksum) (as int64: base_off, as int64: count) as int64 {
      mut as int64: acc = 0
      mut as int64: k = 0
      infinite {
            route {
                  k >= count ==> { break }
                  _ ==> {
                        acc = acc * 31 + was2BulkMemRead8(base_off + k)
                        k = k + 1
                  }
            }
      }
      emit(nice, acc, "ok")
}

program (Wasm20BulkMemoryShowcase) {
      print("=== WebAssembly 2.0: 03 Bulk Memory & Passive Data ===")

      #L 1. Inicializa os 8 bytes "WASM-2.0" do segmento passivo 1 via memory.init + data.drop
      mut as int64: n_init = was2BulkInitPassiveBanner(0)
      mut as int64: b0 = was2BulkMemRead8(0)
      mut as int64: b5 = was2BulkMemRead8(5)
      mut as int64: chk_banner = readAsciiChecksum(0, 8)
      print("passive_banner len=" + n_init + " first_byte=" + b0 + " ver_major_byte=" + b5 + " hash=" + chk_banner)

      #L 2. Preenche regiao [32..39] com 0x5A (90 = 'Z') via memory.fill
      was2BulkMemFill(32, 90, 8)
      print("memory.fill(32,90,8) -> [32]=" + was2BulkMemRead8(32) + " [39]=" + was2BulkMemRead8(39))

      #L 3. Sequencia [64..69] = [10, 20, 30, 40, 50, 60] e copia sobreposta para frente (dst=66 > src=64)
      mut as int64: idx = 0
      infinite {
            route {
                  idx >= 6 ==> { break }
                  _ ==> {
                        was2BulkMemWrite8(64 + idx, (idx + 1) * 10)
                        idx = idx + 1
                  }
            }
      }
      was2BulkMemCopy(66, 64, 4)
      print("overlap_fwd [64..69]=" + was2BulkMemRead8(64) + "," + was2BulkMemRead8(65) + "," + was2BulkMemRead8(66) + "," + was2BulkMemRead8(67) + "," + was2BulkMemRead8(68) + "," + was2BulkMemRead8(69))

      #L 4. Copia sobreposta para tras (dst=64 < src=66, len=4) preservando semantica memmove
      was2BulkMemCopy(64, 66, 4)
      print("overlap_bwd [64..67]=" + was2BulkMemRead8(64) + "," + was2BulkMemRead8(65) + "," + was2BulkMemRead8(66) + "," + was2BulkMemRead8(67))
}
