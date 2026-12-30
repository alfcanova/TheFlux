# 📊 Conformidade Oficial W3C WebAssembly Test Suite (`compliance_wast.py`)

> **Status**: Concluído (486/486 arquivos `.wast`) | **Atualizado em**: `2026-12-30 12:39:30` (início `2026-12-30 12:33:27`)
> **Acervo Oficial W3C**: `vendor/wa-1.0/test/core/`, `vendor/wa-2.0/test/core/`, `vendor/wa-3.0/test/`
> **Executor Interno**: `D:\Projetos\TheFlux\bin\fluxwast.exe` (100% engines nativas `Was1`, `Was2` e `Was3` em FDSL)
> **Colunas**: `mod+rt` (1º montagem/decodificação + validação + instanciação dos módulos positivos; 2º roundtrip normativo `was2wat -> wat2was`) | `mal` (`assert_malformed`) | `inv` (`assert_invalid`) | `lnk` (`register` + `spectest` + `assert_unlinkable`) | `exec` (`invoke`/`get` + `assert_return`/`assert_trap`/`assert_exception`/`assert_exhaustion`) | `asserts` (`aprovadas/total`) | `result` (`✅` se habilitados verdes, `🟦` se não habilitado)

## 📦 Suíte WA1 (WA-1.0): W3C WebAssembly 1.0 Official Test Suite (73/73)

### Tabela de conformidade — página 1

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| address.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    243/243    |   ✅    |
| align.wast                                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    156/156    |   ✅    |
| binary-leb128.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     81/81     |   ✅    |
| binary.wast                                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     82/82     |   ✅    |
| block.wast                                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    171/171    |   ✅    |
| br.wast                                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     84/84     |   ✅    |
| br_if.wast                                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    118/118    |   ✅    |
| br_table.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    168/168    |   ✅    |
| break-drop.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      4/4      |   ✅    |
| call.wast                                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     82/82     |   ✅    |
| call_indirect.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    152/152    |   ✅    |
| comments.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      4/4      |   ✅    |
| const.wast                                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    668/668    |   ✅    |
| conversions.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    435/435    |   ✅    |
| custom.wast                                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     10/10     |   ✅    |
| data.wast                                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     45/45     |   ✅    |
| elem.wast                                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     55/55     |   ✅    |
| endianness.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     69/69     |   ✅    |
| exports.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     82/82     |   ✅    |
| f32.wast                                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2512/2512   |   ✅    |
| f32_bitwise.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    364/364    |   ✅    |
| f32_cmp.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2407/2407   |   ✅    |
| f64.wast                                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2512/2512   |   ✅    |
| f64_bitwise.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    364/364    |   ✅    |
| f64_cmp.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2407/2407   |   ✅    |
| fac.wast                                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |
| float_exprs.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    900/900    |   ✅    |
| float_literals.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    161/161    |   ✅    |
| float_memory.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     90/90     |   ✅    |
| float_misc.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    441/441    |   ✅    |
| forward.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      5/5      |   ✅    |
| func.wast                                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    123/123    |   ✅    |
| func_ptrs.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| globals.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     78/78     |   ✅    |
| i32.wast                                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    443/443    |   ✅    |
| i64.wast                                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    389/389    |   ✅    |
| if.wast                                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    151/151    |   ✅    |
| imports.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    149/149    |   ✅    |
| inline-module.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      1/1      |   ✅    |
| int_exprs.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    108/108    |   ✅    |
| int_literals.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     51/51     |   ✅    |
| labels.wast                                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     29/29     |   ✅    |
| left-to-right.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     96/96     |   ✅    |
| linking.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    118/118    |   ✅    |
| load.wast                                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     97/97     |   ✅    |
| local_get.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| local_set.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     53/53     |   ✅    |
| local_tee.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     97/97     |   ✅    |
| loop.wast                                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     81/81     |   ✅    |
| memory.wast                                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     71/71     |   ✅    |

### Tabela de conformidade — página 2

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| memory_grow.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     94/94     |   ✅    |
| memory_redundancy.wast                               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      8/8      |   ✅    |
| memory_size.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     42/42     |   ✅    |
| memory_trap.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    173/173    |   ✅    |
| names.wast                                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    483/483    |   ✅    |
| nop.wast                                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     88/88     |   ✅    |
| return.wast                                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     84/84     |   ✅    |
| select.wast                                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    111/111    |   ✅    |
| skip-stack-guard-page.wast                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| stack.wast                                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      5/5      |   ✅    |
| start.wast                                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     19/19     |   ✅    |
| store.wast                                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     68/68     |   ✅    |
| switch.wast                                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     28/28     |   ✅    |
| token.wast                                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      2/2      |   ✅    |
| traps.wast                                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| type.wast                                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      5/5      |   ✅    |
| unreachable.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     62/62     |   ✅    |
| unreached-invalid.wast                               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    111/111    |   ✅    |
| unwind.wast                                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     50/50     |   ✅    |
| utf8-custom-section-id.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |
| utf8-import-field.wast                               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |
| utf8-import-module.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |
| utf8-invalid-encoding.wast                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |

### Relatório Sintético — WA-1.0

#### Resumo por Coluna (Arquivos `.wast`)

|  Coluna |  Verdes (OK+🟦) | Aprovados | Reprovados | Não Hab. | Total | Taxa    | Status |
| ------- | -------------- | --------- | ---------- | -------- | ----- | ------- | ------ |
| mod+rt  |             73 |        73 |          0 |        0 |    73 | 100.00% |   ✅   |
| mal     |             73 |        73 |          0 |        0 |    73 | 100.00% |   ✅   |
| inv     |             73 |        73 |          0 |        0 |    73 | 100.00% |   ✅   |
| lnk     |             73 |        73 |          0 |        0 |    73 | 100.00% |   ✅   |
| exec    |             73 |        73 |          0 |        0 |    73 | 100.00% |   ✅   |
| result  |             73 |        73 |          0 |        0 |    73 | 100.00% |   ✅   |

#### Contagem Granular de Diretivas e Asserções Normativas W3C

|          Categoria Normativa          | Aprovadas | Total | Não Hab. | Taxa    | Status |
| ------------------------------------- | --------- | ----- | -------- | ------- | ------ |
| Módulos Positivos (`mod`)             |       780 |   780 |        0 | 100.00% |     ✅ |
| Roundtrip `was2wat -> wat2was` (`rt`) |       780 |   780 |        0 | 100.00% |     ✅ |
| Rejeição Léxica/Binária (`mal`)       |      1091 |  1091 |        0 | 100.00% |     ✅ |
| Rejeição de Validação (`inv`)         |       989 |   989 |        0 | 100.00% |     ✅ |
| Linkagem & Registro (`lnk`)           |       105 |   105 |        0 | 100.00% |     ✅ |
| Execução & Asserções (`exec`)         |     16305 | 16305 |        0 | 100.00% |     ✅ |
| TOTAL DE DIRETIVAS W3C (`asserts`)    |     19270 | 19270 |        0 | 100.00% |     ✅ |

## 📦 Suíte WA2 (WA-2.0): W3C WebAssembly 2.0 Official Test Suite (Core + SIMD) (148/148)

### Tabela de conformidade — Core Specification (`core/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| core/address.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    260/260    |   ✅    |
| core/align.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    162/162    |   ✅    |
| core/binary-leb128.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     91/91     |   ✅    |
| core/binary.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    136/136    |   ✅    |
| core/block.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    223/223    |   ✅    |
| core/br.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     97/97     |   ✅    |
| core/br_if.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    118/118    |   ✅    |
| core/br_table.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    174/174    |   ✅    |
| core/bulk.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    117/117    |   ✅    |
| core/call.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     91/91     |   ✅    |
| core/call_indirect.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    172/172    |   ✅    |
| core/comments.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      8/8      |   ✅    |
| core/const.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    778/778    |   ✅    |
| core/conversions.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    619/619    |   ✅    |
| core/custom.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| core/data.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     61/61     |   ✅    |
| core/elem.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     98/98     |   ✅    |
| core/endianness.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     69/69     |   ✅    |
| core/exports.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     96/96     |   ✅    |
| core/f32.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2514/2514   |   ✅    |
| core/f32_bitwise.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    364/364    |   ✅    |
| core/f32_cmp.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2407/2407   |   ✅    |
| core/f64.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2514/2514   |   ✅    |
| core/f64_bitwise.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    364/364    |   ✅    |
| core/f64_cmp.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2407/2407   |   ✅    |
| core/fac.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      8/8      |   ✅    |
| core/float_exprs.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    927/927    |   ✅    |
| core/float_literals.wast                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    179/179    |   ✅    |
| core/float_memory.wast                               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     90/90     |   ✅    |
| core/float_misc.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    471/471    |   ✅    |
| core/forward.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      5/5      |   ✅    |
| core/func.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    172/172    |   ✅    |
| core/func_ptrs.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| core/global.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    110/110    |   ✅    |
| core/i32.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    460/460    |   ✅    |
| core/i64.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    416/416    |   ✅    |
| core/if.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    241/241    |   ✅    |
| core/imports.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    178/178    |   ✅    |
| core/inline-module.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      1/1      |   ✅    |
| core/int_exprs.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    108/108    |   ✅    |
| core/int_literals.wast                               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     51/51     |   ✅    |
| core/labels.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     29/29     |   ✅    |
| core/left-to-right.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     96/96     |   ✅    |
| core/linking.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    132/132    |   ✅    |
| core/load.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     97/97     |   ✅    |
| core/local_get.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| core/local_set.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     53/53     |   ✅    |
| core/local_tee.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     97/97     |   ✅    |
| core/loop.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    120/120    |   ✅    |
| core/memory.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     88/88     |   ✅    |
| core/memory_copy.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   4450/4450   |   ✅    |
| core/memory_fill.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    100/100    |   ✅    |
| core/memory_grow.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    104/104    |   ✅    |
| core/memory_init.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    240/240    |   ✅    |
| core/memory_redundancy.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      8/8      |   ✅    |
| core/memory_size.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     42/42     |   ✅    |
| core/memory_trap.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    182/182    |   ✅    |
| core/names.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    486/486    |   ✅    |
| core/nop.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     88/88     |   ✅    |
| core/obsolete-keywords.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| core/ref_func.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     17/17     |   ✅    |
| core/ref_is_null.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     16/16     |   ✅    |
| core/ref_null.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      3/3      |   ✅    |
| core/return.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     84/84     |   ✅    |
| core/select.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    148/148    |   ✅    |
| core/skip-stack-guard-page.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| core/stack.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |
| core/start.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     20/20     |   ✅    |
| core/store.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     68/68     |   ✅    |
| core/switch.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     28/28     |   ✅    |
| core/table-sub.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      2/2      |   ✅    |
| core/table.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     19/19     |   ✅    |
| core/table_copy.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   1728/1728   |   ✅    |
| core/table_fill.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     45/45     |   ✅    |
| core/table_get.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     16/16     |   ✅    |
| core/table_grow.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     58/58     |   ✅    |
| core/table_init.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    780/780    |   ✅    |
| core/table_set.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     26/26     |   ✅    |
| core/table_size.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     39/39     |   ✅    |
| core/token.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     58/58     |   ✅    |
| core/traps.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| core/type.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      3/3      |   ✅    |
| core/unreachable.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     64/64     |   ✅    |
| core/unreached-invalid.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    118/118    |   ✅    |
| core/unreached-valid.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |
| core/unwind.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     50/50     |   ✅    |
| core/utf8-custom-section-id.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |
| core/utf8-import-field.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |
| core/utf8-import-module.wast                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |
| core/utf8-invalid-encoding.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |

### Tabela de conformidade — Fixed-Width 128-bit SIMD (`core/simd/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| core/simd/simd_address.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     49/49     |   ✅    |
| core/simd/simd_align.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    100/100    |   ✅    |
| core/simd/simd_bit_shift.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    252/252    |   ✅    |
| core/simd/simd_bitwise.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    169/169    |   ✅    |
| core/simd/simd_boolean.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    277/277    |   ✅    |
| core/simd/simd_const.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    757/757    |   ✅    |
| core/simd/simd_conversions.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    282/282    |   ✅    |
| core/simd/simd_f32x4.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    790/790    |   ✅    |
| core/simd/simd_f32x4_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   1822/1822   |   ✅    |
| core/simd/simd_f32x4_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2607/2607   |   ✅    |
| core/simd/simd_f32x4_pmin_pmax.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   3887/3887   |   ✅    |
| core/simd/simd_f32x4_rounding.wast                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    201/201    |   ✅    |
| core/simd/simd_f64x2.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    803/803    |   ✅    |
| core/simd/simd_f64x2_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   1825/1825   |   ✅    |
| core/simd/simd_f64x2_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2685/2685   |   ✅    |
| core/simd/simd_f64x2_pmin_pmax.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   3887/3887   |   ✅    |
| core/simd/simd_f64x2_rounding.wast                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    201/201    |   ✅    |
| core/simd/simd_i16x8_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    194/194    |   ✅    |
| core/simd/simd_i16x8_arith2.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    172/172    |   ✅    |
| core/simd/simd_i16x8_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    465/465    |   ✅    |
| core/simd/simd_i16x8_extadd_pairwise_i8x16.wast      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     21/21     |   ✅    |
| core/simd/simd_i16x8_extmul_i8x16.wast               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    117/117    |   ✅    |
| core/simd/simd_i16x8_q15mulr_sat_s.wast              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     30/30     |   ✅    |
| core/simd/simd_i16x8_sat_arith.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    222/222    |   ✅    |
| core/simd/simd_i32x4_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    194/194    |   ✅    |
| core/simd/simd_i32x4_arith2.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    149/149    |   ✅    |
| core/simd/simd_i32x4_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    475/475    |   ✅    |
| core/simd/simd_i32x4_dot_i16x8.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     32/32     |   ✅    |
| core/simd/simd_i32x4_extadd_pairwise_i16x8.wast      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     21/21     |   ✅    |
| core/simd/simd_i32x4_extmul_i16x8.wast               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    117/117    |   ✅    |
| core/simd/simd_i32x4_trunc_sat_f32x4.wast            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    107/107    |   ✅    |
| core/simd/simd_i32x4_trunc_sat_f64x2.wast            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    107/107    |   ✅    |
| core/simd/simd_i64x2_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    200/200    |   ✅    |
| core/simd/simd_i64x2_arith2.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     25/25     |   ✅    |
| core/simd/simd_i64x2_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    113/113    |   ✅    |
| core/simd/simd_i64x2_extmul_i32x4.wast               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    117/117    |   ✅    |
| core/simd/simd_i8x16_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    131/131    |   ✅    |
| core/simd/simd_i8x16_arith2.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    211/211    |   ✅    |
| core/simd/simd_i8x16_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    445/445    |   ✅    |
| core/simd/simd_i8x16_sat_arith.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    214/214    |   ✅    |
| core/simd/simd_int_to_int_extend.wast                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    253/253    |   ✅    |
| core/simd/simd_lane.wast                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    475/475    |   ✅    |
| core/simd/simd_linking.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      3/3      |   ✅    |
| core/simd/simd_load.wast                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     39/39     |   ✅    |
| core/simd/simd_load16_lane.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| core/simd/simd_load32_lane.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     24/24     |   ✅    |
| core/simd/simd_load64_lane.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     16/16     |   ✅    |
| core/simd/simd_load8_lane.wast                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     52/52     |   ✅    |
| core/simd/simd_load_extend.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    104/104    |   ✅    |
| core/simd/simd_load_splat.wast                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    126/126    |   ✅    |
| core/simd/simd_load_zero.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     39/39     |   ✅    |
| core/simd/simd_select.wast                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |
| core/simd/simd_splat.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    185/185    |   ✅    |
| core/simd/simd_store.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     28/28     |   ✅    |
| core/simd/simd_store16_lane.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| core/simd/simd_store32_lane.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     24/24     |   ✅    |
| core/simd/simd_store64_lane.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     16/16     |   ✅    |
| core/simd/simd_store8_lane.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     52/52     |   ✅    |

### Relatório Sintético — WA-2.0

#### Resumo por Coluna (Arquivos `.wast`)

|  Coluna |  Verdes (OK+🟦) | Aprovados | Reprovados | Não Hab. | Total | Taxa    | Status |
| ------- | -------------- | --------- | ---------- | -------- | ----- | ------- | ------ |
| mod+rt  |            148 |       148 |          0 |        0 |   148 | 100.00% |   ✅   |
| mal     |            148 |       148 |          0 |        0 |   148 | 100.00% |   ✅   |
| inv     |            148 |       148 |          0 |        0 |   148 | 100.00% |   ✅   |
| lnk     |            148 |       148 |          0 |        0 |   148 | 100.00% |   ✅   |
| exec    |            148 |       148 |          0 |        0 |   148 | 100.00% |   ✅   |
| result  |            148 |       148 |          0 |        0 |   148 | 100.00% |   ✅   |

#### Contagem Granular de Diretivas e Asserções Normativas W3C

|          Categoria Normativa          | Aprovadas | Total | Não Hab. | Taxa    | Status |
| ------------------------------------- | --------- | ----- | -------- | ------- | ------ |
| Módulos Positivos (`mod`)             |      1599 |  1599 |        0 | 100.00% |     ✅ |
| Roundtrip `was2wat -> wat2was` (`rt`) |      1599 |  1599 |        0 | 100.00% |     ✅ |
| Rejeição Léxica/Binária (`mal`)       |      1810 |  1810 |        0 | 100.00% |     ✅ |
| Rejeição de Validação (`inv`)         |      2146 |  2146 |        0 | 100.00% |     ✅ |
| Linkagem & Registro (`lnk`)           |       105 |   105 |        0 | 100.00% |     ✅ |
| Execução & Asserções (`exec`)         |     48346 | 48346 |        0 | 100.00% |     ✅ |
| TOTAL DE DIRETIVAS W3C (`asserts`)    |     54006 | 54006 |        0 | 100.00% |     ✅ |

## 📦 Suíte WA3 (WA-3.0): W3C WebAssembly 3.0 Official Test Suite (Core + GC + Memory64 + Exceptions + Relaxed SIMD + Custom + Legacy) (265/265)

### Tabela de conformidade — Core Specification (`core/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| core/address.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    260/260    |   ✅    |
| core/align.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    165/165    |   ✅    |
| core/annotations.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     74/74     |   ✅    |
| core/binary-leb128.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     91/91     |   ✅    |
| core/binary.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    127/127    |   ✅    |
| core/block.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    223/223    |   ✅    |
| core/br.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     97/97     |   ✅    |
| core/br_if.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    119/119    |   ✅    |
| core/br_on_non_null.wast                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     12/12     |   ✅    |
| core/br_on_null.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     10/10     |   ✅    |
| core/br_table.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    186/186    |   ✅    |
| core/call.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     91/91     |   ✅    |
| core/call_indirect.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    172/172    |   ✅    |
| core/call_ref.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     35/35     |   ✅    |
| core/comments.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      8/8      |   ✅    |
| core/const.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    778/778    |   ✅    |
| core/conversions.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    619/619    |   ✅    |
| core/custom.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| core/data.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     65/65     |   ✅    |
| core/elem.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    151/151    |   ✅    |
| core/endianness.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     69/69     |   ✅    |
| core/exports.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     97/97     |   ✅    |
| core/f32.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2514/2514   |   ✅    |
| core/f32_bitwise.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    364/364    |   ✅    |
| core/f32_cmp.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2407/2407   |   ✅    |
| core/f64.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2514/2514   |   ✅    |
| core/f64_bitwise.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    364/364    |   ✅    |
| core/f64_cmp.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2407/2407   |   ✅    |
| core/fac.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      8/8      |   ✅    |
| core/float_exprs.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    927/927    |   ✅    |
| core/float_literals.wast                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    179/179    |   ✅    |
| core/float_memory.wast                               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     90/90     |   ✅    |
| core/float_misc.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    471/471    |   ✅    |
| core/forward.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      5/5      |   ✅    |
| core/func.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    175/175    |   ✅    |
| core/func_ptrs.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| core/global.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    124/124    |   ✅    |
| core/i32.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    460/460    |   ✅    |
| core/i64.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    416/416    |   ✅    |
| core/id.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |
| core/if.wast                                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    241/241    |   ✅    |
| core/imports.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    218/218    |   ✅    |
| core/inline-module.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      1/1      |   ✅    |
| core/instance.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     23/23     |   ✅    |
| core/int_exprs.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    108/108    |   ✅    |
| core/int_literals.wast                               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     51/51     |   ✅    |
| core/labels.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     29/29     |   ✅    |
| core/left-to-right.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     96/96     |   ✅    |
| core/linking.wast                                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    163/163    |   ✅    |
| core/load.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     97/97     |   ✅    |
| core/local_get.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| core/local_init.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     10/10     |   ✅    |
| core/local_set.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     53/53     |   ✅    |
| core/local_tee.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     98/98     |   ✅    |
| core/loop.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    120/120    |   ✅    |
| core/memory.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     90/90     |   ✅    |
| core/memory_grow.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    106/106    |   ✅    |
| core/memory_redundancy.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      8/8      |   ✅    |
| core/memory_size.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     42/42     |   ✅    |
| core/memory_trap.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    182/182    |   ✅    |
| core/names.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    486/486    |   ✅    |
| core/nop.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     88/88     |   ✅    |
| core/obsolete-keywords.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| core/ref.wast                                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     13/13     |   ✅    |
| core/ref_as_non_null.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |
| core/ref_func.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     17/17     |   ✅    |
| core/ref_is_null.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     22/22     |   ✅    |
| core/ref_null.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     34/34     |   ✅    |
| core/return.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     84/84     |   ✅    |
| core/return_call.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     47/47     |   ✅    |
| core/return_call_indirect.wast                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     79/79     |   ✅    |
| core/return_call_ref.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     51/51     |   ✅    |
| core/select.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    157/157    |   ✅    |
| core/skip-stack-guard-page.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| core/stack.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |
| core/start.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     20/20     |   ✅    |
| core/store.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     68/68     |   ✅    |
| core/switch.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     28/28     |   ✅    |
| core/table.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     46/46     |   ✅    |
| core/table_get.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     16/16     |   ✅    |
| core/table_grow.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     58/58     |   ✅    |
| core/table_set.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     26/26     |   ✅    |
| core/table_size.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     39/39     |   ✅    |
| core/token.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     61/61     |   ✅    |
| core/traps.wast                                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| core/type-canon.wast                                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      2/2      |   ✅    |
| core/type-equivalence.wast                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     32/32     |   ✅    |
| core/type-rec.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     27/27     |   ✅    |
| core/type.wast                                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      3/3      |   ✅    |
| core/unreachable.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     64/64     |   ✅    |
| core/unreached-invalid.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    121/121    |   ✅    |
| core/unreached-valid.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     13/13     |   ✅    |
| core/unwind.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     50/50     |   ✅    |
| core/utf8-custom-section-id.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |
| core/utf8-import-field.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |
| core/utf8-import-module.wast                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |
| core/utf8-invalid-encoding.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    176/176    |   ✅    |

### Tabela de conformidade — Bulk Memory & Table Operations (`core/bulk-memory/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| core/bulk-memory/bulk.wast                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    117/117    |   ✅    |
| core/bulk-memory/memory_copy.wast                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   4450/4450   |   ✅    |
| core/bulk-memory/memory_fill.wast                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    100/100    |   ✅    |
| core/bulk-memory/memory_init.wast                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    240/240    |   ✅    |
| core/bulk-memory/table-sub.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      3/3      |   ✅    |
| core/bulk-memory/table_copy.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   1728/1728   |   ✅    |
| core/bulk-memory/table_fill.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     45/45     |   ✅    |
| core/bulk-memory/table_init.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    780/780    |   ✅    |

### Tabela de conformidade — Exception Handling (`core/exceptions/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| core/exceptions/tag.wast                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     10/10     |   ✅    |
| core/exceptions/throw.wast                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     13/13     |   ✅    |
| core/exceptions/throw_ref.wast                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     15/15     |   ✅    |
| core/exceptions/try_table.wast                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     62/62     |   ✅    |

### Tabela de conformidade — Garbage Collection & Typed References (`core/gc/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| core/gc/array.wast                                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     54/54     |   ✅    |
| core/gc/array_copy.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     35/35     |   ✅    |
| core/gc/array_fill.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     17/17     |   ✅    |
| core/gc/array_init_data.wast                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     46/46     |   ✅    |
| core/gc/array_init_elem.wast                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     23/23     |   ✅    |
| core/gc/array_new_data.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     28/28     |   ✅    |
| core/gc/array_new_elem.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     22/22     |   ✅    |
| core/gc/binary-gc.wast                               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      1/1      |   ✅    |
| core/gc/br_on_cast.wast                              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     37/37     |   ✅    |
| core/gc/br_on_cast_fail.wast                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     37/37     |   ✅    |
| core/gc/extern.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     18/18     |   ✅    |
| core/gc/i31.wast                                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     73/73     |   ✅    |
| core/gc/ref_cast.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     45/45     |   ✅    |
| core/gc/ref_eq.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     89/89     |   ✅    |
| core/gc/ref_test.wast                                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     71/71     |   ✅    |
| core/gc/struct.wast                                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     30/30     |   ✅    |
| core/gc/type-subtyping.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    117/117    |   ✅    |

### Tabela de conformidade — Memory64 & Table64 (`core/memory64/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| core/memory64/address64.wast                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    242/242    |   ✅    |
| core/memory64/align64.wast                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    157/157    |   ✅    |
| core/memory64/binary_leb128_64.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      2/2      |   ✅    |
| core/memory64/bulk64.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     70/70     |   ✅    |
| core/memory64/call_indirect64.wast                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      2/2      |   ✅    |
| core/memory64/endianness64.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     69/69     |   ✅    |
| core/memory64/float_memory64.wast                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     90/90     |   ✅    |
| core/memory64/load64.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     97/97     |   ✅    |
| core/memory64/memory64-imports.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     78/78     |   ✅    |
| core/memory64/memory64.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     69/69     |   ✅    |
| core/memory64/memory_copy64.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   4450/4450   |   ✅    |
| core/memory64/memory_fill64.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    100/100    |   ✅    |
| core/memory64/memory_grow64.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     49/49     |   ✅    |
| core/memory64/memory_init64.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    240/240    |   ✅    |
| core/memory64/memory_redundancy64.wast               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      8/8      |   ✅    |
| core/memory64/memory_trap64.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    172/172    |   ✅    |
| core/memory64/table64.wast                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     14/14     |   ✅    |
| core/memory64/table_copy64.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   1728/1728   |   ✅    |
| core/memory64/table_copy_mixed.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      4/4      |   ✅    |
| core/memory64/table_fill64.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     80/80     |   ✅    |
| core/memory64/table_get64.wast                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| core/memory64/table_grow64.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     22/22     |   ✅    |
| core/memory64/table_init64.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    876/876    |   ✅    |
| core/memory64/table_set64.wast                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     19/19     |   ✅    |
| core/memory64/table_size64.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     37/37     |   ✅    |

### Tabela de conformidade — Multiple Memories (`core/multi-memory/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| core/multi-memory/address0.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     92/92     |   ✅    |
| core/multi-memory/address1.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    127/127    |   ✅    |
| core/multi-memory/align0.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      5/5      |   ✅    |
| core/multi-memory/binary0.wast                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |
| core/multi-memory/data0.wast                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |
| core/multi-memory/data1.wast                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     14/14     |   ✅    |
| core/multi-memory/data_drop0.wast                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| core/multi-memory/exports0.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      8/8      |   ✅    |
| core/multi-memory/float_exprs0.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     14/14     |   ✅    |
| core/multi-memory/float_exprs1.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      3/3      |   ✅    |
| core/multi-memory/float_memory0.wast                 |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     30/30     |   ✅    |
| core/multi-memory/imports0.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      8/8      |   ✅    |
| core/multi-memory/imports1.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      5/5      |   ✅    |
| core/multi-memory/imports2.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     20/20     |   ✅    |
| core/multi-memory/imports3.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     10/10     |   ✅    |
| core/multi-memory/imports4.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     16/16     |   ✅    |
| core/multi-memory/linking0.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      6/6      |   ✅    |
| core/multi-memory/linking1.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     14/14     |   ✅    |
| core/multi-memory/linking2.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| core/multi-memory/linking3.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     14/14     |   ✅    |
| core/multi-memory/load0.wast                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      3/3      |   ✅    |
| core/multi-memory/load1.wast                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     18/18     |   ✅    |
| core/multi-memory/load2.wast                         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     38/38     |   ✅    |
| core/multi-memory/memory-multi.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      6/6      |   ✅    |
| core/multi-memory/memory_copy0.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     29/29     |   ✅    |
| core/multi-memory/memory_copy1.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     14/14     |   ✅    |
| core/multi-memory/memory_fill0.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     16/16     |   ✅    |
| core/multi-memory/memory_grow.wast                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     51/51     |   ✅    |
| core/multi-memory/memory_init0.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     13/13     |   ✅    |
| core/multi-memory/memory_size0.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      8/8      |   ✅    |
| core/multi-memory/memory_size1.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     15/15     |   ✅    |
| core/multi-memory/memory_size2.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     21/21     |   ✅    |
| core/multi-memory/memory_size3.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      2/2      |   ✅    |
| core/multi-memory/memory_size_import.wast            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |
| core/multi-memory/memory_trap0.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     14/14     |   ✅    |
| core/multi-memory/memory_trap1.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    168/168    |   ✅    |
| core/multi-memory/start0.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      9/9      |   ✅    |
| core/multi-memory/store0.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      5/5      |   ✅    |
| core/multi-memory/store1.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     13/13     |   ✅    |
| core/multi-memory/store2.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     25/25     |   ✅    |
| core/multi-memory/traps0.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     15/15     |   ✅    |

### Tabela de conformidade — Relaxed SIMD (`core/relaxed-simd/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| core/relaxed-simd/i16x8_relaxed_q15mulr_s.wast       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      3/3      |   ✅    |
| core/relaxed-simd/i32x4_relaxed_trunc.wast           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      1/1      |   ✅    |
| core/relaxed-simd/i8x16_relaxed_swizzle.wast         |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      6/6      |   ✅    |
| core/relaxed-simd/relaxed_dot_product.wast           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| core/relaxed-simd/relaxed_laneselect.wast            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     12/12     |   ✅    |
| core/relaxed-simd/relaxed_madd_nmadd.wast            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     19/19     |   ✅    |
| core/relaxed-simd/relaxed_min_max.wast               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     25/25     |   ✅    |

### Tabela de conformidade — Fixed-Width 128-bit SIMD (`core/simd/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| core/simd/simd_address.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     49/49     |   ✅    |
| core/simd/simd_align.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    100/100    |   ✅    |
| core/simd/simd_bit_shift.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    252/252    |   ✅    |
| core/simd/simd_bitwise.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    169/169    |   ✅    |
| core/simd/simd_boolean.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    277/277    |   ✅    |
| core/simd/simd_const.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    758/758    |   ✅    |
| core/simd/simd_conversions.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    282/282    |   ✅    |
| core/simd/simd_f32x4.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    790/790    |   ✅    |
| core/simd/simd_f32x4_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   1822/1822   |   ✅    |
| core/simd/simd_f32x4_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2607/2607   |   ✅    |
| core/simd/simd_f32x4_pmin_pmax.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   3887/3887   |   ✅    |
| core/simd/simd_f32x4_rounding.wast                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    201/201    |   ✅    |
| core/simd/simd_f64x2.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    803/803    |   ✅    |
| core/simd/simd_f64x2_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   1825/1825   |   ✅    |
| core/simd/simd_f64x2_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   2685/2685   |   ✅    |
| core/simd/simd_f64x2_pmin_pmax.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |   3887/3887   |   ✅    |
| core/simd/simd_f64x2_rounding.wast                   |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    201/201    |   ✅    |
| core/simd/simd_i16x8_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    194/194    |   ✅    |
| core/simd/simd_i16x8_arith2.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    172/172    |   ✅    |
| core/simd/simd_i16x8_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    465/465    |   ✅    |
| core/simd/simd_i16x8_extadd_pairwise_i8x16.wast      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     21/21     |   ✅    |
| core/simd/simd_i16x8_extmul_i8x16.wast               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    117/117    |   ✅    |
| core/simd/simd_i16x8_q15mulr_sat_s.wast              |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     30/30     |   ✅    |
| core/simd/simd_i16x8_sat_arith.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    222/222    |   ✅    |
| core/simd/simd_i32x4_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    194/194    |   ✅    |
| core/simd/simd_i32x4_arith2.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    149/149    |   ✅    |
| core/simd/simd_i32x4_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    475/475    |   ✅    |
| core/simd/simd_i32x4_dot_i16x8.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     32/32     |   ✅    |
| core/simd/simd_i32x4_extadd_pairwise_i16x8.wast      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     21/21     |   ✅    |
| core/simd/simd_i32x4_extmul_i16x8.wast               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    117/117    |   ✅    |
| core/simd/simd_i32x4_trunc_sat_f32x4.wast            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    107/107    |   ✅    |
| core/simd/simd_i32x4_trunc_sat_f64x2.wast            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    107/107    |   ✅    |
| core/simd/simd_i64x2_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    200/200    |   ✅    |
| core/simd/simd_i64x2_arith2.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     25/25     |   ✅    |
| core/simd/simd_i64x2_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    113/113    |   ✅    |
| core/simd/simd_i64x2_extmul_i32x4.wast               |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    117/117    |   ✅    |
| core/simd/simd_i8x16_arith.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    131/131    |   ✅    |
| core/simd/simd_i8x16_arith2.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    211/211    |   ✅    |
| core/simd/simd_i8x16_cmp.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    445/445    |   ✅    |
| core/simd/simd_i8x16_sat_arith.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    214/214    |   ✅    |
| core/simd/simd_int_to_int_extend.wast                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    253/253    |   ✅    |
| core/simd/simd_lane.wast                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    475/475    |   ✅    |
| core/simd/simd_linking.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      3/3      |   ✅    |
| core/simd/simd_load.wast                             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     39/39     |   ✅    |
| core/simd/simd_load16_lane.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| core/simd/simd_load32_lane.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     24/24     |   ✅    |
| core/simd/simd_load64_lane.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     16/16     |   ✅    |
| core/simd/simd_load8_lane.wast                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     52/52     |   ✅    |
| core/simd/simd_load_extend.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    104/104    |   ✅    |
| core/simd/simd_load_splat.wast                       |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    126/126    |   ✅    |
| core/simd/simd_load_zero.wast                        |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     39/39     |   ✅    |
| core/simd/simd_memory-multi.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      1/1      |   ✅    |
| core/simd/simd_select.wast                           |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |
| core/simd/simd_splat.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |    185/185    |   ✅    |
| core/simd/simd_store.wast                            |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     28/28     |   ✅    |
| core/simd/simd_store16_lane.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     36/36     |   ✅    |
| core/simd/simd_store32_lane.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     24/24     |   ✅    |
| core/simd/simd_store64_lane.wast                     |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     16/16     |   ✅    |
| core/simd/simd_store8_lane.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     52/52     |   ✅    |

### Tabela de conformidade — Custom Annotations & Metadata (`custom/**/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| custom/custom/custom_annot.wast                      |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     17/17     |   ✅    |
| custom/metadata.code.branch_hint/branch_hint.wast    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      4/4      |   ✅    |
| custom/name/name_annot.wast                          |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |      7/7      |   ✅    |

### Tabela de conformidade — Legacy Exceptions [Depreciado pré-Wasm 3.0] (`legacy/**/*.wast`)

| arquivo                                              |  mod+rt  |   mal   |  inv   |   lnk   |   exec  |    asserts    | result  |
| ---------------------------------------------------- | -------- | ------- | ------ | ------- | ------- | ------------- | ------- |
| legacy/exceptions/core/rethrow.wast                  |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     16/16     |   ✅    |
| legacy/exceptions/core/throw.wast                    |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     11/11     |   ✅    |
| legacy/exceptions/core/try_catch.wast                |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     43/43     |   ✅    |
| legacy/exceptions/core/try_delegate.wast             |   ✅✅   |    ✅    |   ✅   |    ✅    |    ✅   |     26/26     |   ✅    |

### Relatório Sintético — WA-3.0

#### Resumo por Coluna (Arquivos `.wast`)

|  Coluna |  Verdes (OK+🟦) | Aprovados | Reprovados | Não Hab. | Total | Taxa    | Status |
| ------- | -------------- | --------- | ---------- | -------- | ----- | ------- | ------ |
| mod+rt  |            265 |       265 |          0 |        0 |   265 | 100.00% |   ✅   |
| mal     |            265 |       265 |          0 |        0 |   265 | 100.00% |   ✅   |
| inv     |            265 |       265 |          0 |        0 |   265 | 100.00% |   ✅   |
| lnk     |            265 |       265 |          0 |        0 |   265 | 100.00% |   ✅   |
| exec    |            265 |       265 |          0 |        0 |   265 | 100.00% |   ✅   |
| result  |            265 |       265 |          0 |        0 |   265 | 100.00% |   ✅   |

#### Contagem Granular de Diretivas e Asserções Normativas W3C

|          Categoria Normativa          | Aprovadas | Total | Não Hab. | Taxa    | Status |
| ------------------------------------- | --------- | ----- | -------- | ------- | ------ |
| Módulos Positivos (`mod`)             |      2246 |  2246 |        0 | 100.00% |     ✅ |
| Roundtrip `was2wat -> wat2was` (`rt`) |      2246 |  2246 |        0 | 100.00% |     ✅ |
| Rejeição Léxica/Binária (`mal`)       |      1966 |  1966 |        0 | 100.00% |     ✅ |
| Rejeição de Validação (`inv`)         |      2722 |  2722 |        0 | 100.00% |     ✅ |
| Linkagem & Registro (`lnk`)           |       281 |   281 |        0 | 100.00% |     ✅ |
| Execução & Asserções (`exec`)         |     58108 | 58108 |        0 | 100.00% |     ✅ |
| TOTAL DE DIRETIVAS W3C (`asserts`)    |     65323 | 65323 |        0 | 100.00% |     ✅ |

## 📈 Relatório Sintético Consolidado

#### Resumo por Coluna (Arquivos `.wast`)

|  Coluna |  Verdes (OK+🟦) | Aprovados | Reprovados | Não Hab. | Total | Taxa    | Status |
| ------- | -------------- | --------- | ---------- | -------- | ----- | ------- | ------ |
| mod+rt  |            486 |       486 |          0 |        0 |   486 | 100.00% |   ✅   |
| mal     |            486 |       486 |          0 |        0 |   486 | 100.00% |   ✅   |
| inv     |            486 |       486 |          0 |        0 |   486 | 100.00% |   ✅   |
| lnk     |            486 |       486 |          0 |        0 |   486 | 100.00% |   ✅   |
| exec    |            486 |       486 |          0 |        0 |   486 | 100.00% |   ✅   |
| result  |            486 |       486 |          0 |        0 |   486 | 100.00% |   ✅   |

#### Contagem Granular de Diretivas e Asserções Normativas W3C

|          Categoria Normativa          | Aprovadas |  Total | Não Hab. | Taxa    | Status |
| ------------------------------------- | --------- | ------ | -------- | ------- | ------ |
| Módulos Positivos (`mod`)             |      4625 |   4625 |        0 | 100.00% |     ✅ |
| Roundtrip `was2wat -> wat2was` (`rt`) |      4625 |   4625 |        0 | 100.00% |     ✅ |
| Rejeição Léxica/Binária (`mal`)       |      4867 |   4867 |        0 | 100.00% |     ✅ |
| Rejeição de Validação (`inv`)         |      5857 |   5857 |        0 | 100.00% |     ✅ |
| Linkagem & Registro (`lnk`)           |       491 |    491 |        0 | 100.00% |     ✅ |
| Execução & Asserções (`exec`)         |    122759 | 122759 |        0 | 100.00% |     ✅ |
| TOTAL DE DIRETIVAS W3C (`asserts`)    |    138599 | 138599 |        0 | 100.00% |     ✅ |

#### 🟦 Não Habilitados / Não Aplicáveis

Nenhuma verificação marcada como não habilitada nesta execução.

## 📊 Relatório de Regressão vs Baseline Fixa

- **Baseline de referência (fixa):** `examples/00_Standarts/compliance_WAST_ALL00.md`
- **Relatório atual:** `examples/00_Standarts/compliance_WAST_ALL01.md`

| Métrica | Baseline 00 | Atual 01 | Delta |
| :--- | ---: | ---: | ---: |
| `mod+rt` | 486/486 | 486/486 | = |
| `mal` | 486/486 | 486/486 | = |
| `inv` | 486/486 | 486/486 | = |
| `lnk` | 486/486 | 486/486 | = |
| `exec` | 486/486 | 486/486 | = |
| `result` | 486/486 | 486/486 | = |
| `asserts` | 138599/138599 | 138599/138599 | = |

### ❌ Regressões Detectadas (✅/🟦 → ❌): 0

Nenhuma regressão detectada em relação à baseline `examples/00_Standarts/compliance_WAST_ALL00.md`.

### ✅ Melhorias Detectadas (❌ → ✅): 0

Nenhuma melhoria pontual em relação à baseline.

## 🔍 Detalhamento de Erros e Evidências (0 arquivo(s) com divergência / 0 evidência(s) listada(s))

Nenhuma falha ou divergência detectada em nenhuma diretiva W3C `.wast`.
