# 📊 Comparativo WebAssembly Interno vs. Executores Externos (`compliance_wasmer.py`)

> **Status**: Concluído (380/380 arquivos) | **Atualizado em**: `2026-12-28 14:43:12` (início `2026-12-28 14:13:20`)
> **Suítes**: `examples/Canon/`
> **VM Interna**: `D:\Projetos\TheFlux\bin\fluxwas.exe`
> **Validadores/Executores Externos**: wasmer=`D:\Projetos\TheFlux\vendor\wasmer-7.6.0\bin\wasmer.exe` | node=`C:\Program Files\nodejs\node.EXE` | wat2wasm=`D:\Projetos\TheFlux\vendor\wabt-1.0.42\bin\wat2wasm.exe` | wasm-validate=`D:\Projetos\TheFlux\vendor\wabt-1.0.42\bin\wasm-validate.exe` | wasm-tools=`D:\Projetos\TheFlux\vendor\wasm-tools-1.264.0\wasm-tools.exe`
> **Colunas**: `in` | `int/ext 1.0`, `2.0`, `3.0` (1º VM interna TheFlux, 2º `wasmer` + `node` WASI) | `wabt 1.0/2.0` (1º WABT 1.0, 2º WABT 2.0) | `result`

## 📦 Suíte CA: Canon (Linguagem & Standard Library) (380/380)

### Programas Regulares de Execução

#### Tabela de conformidade — página 1

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfAccessors.flux                                             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfAgent.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfArithmetic.flux                                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfAs.flux                                                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfAssignmentArithmetic.flux                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfAssignmentBitwise.flux                                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfAsync.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfAwait.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfBitwise.flux                                               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfBool.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 2

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfBorrow.flux                                                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfBreak.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfBuscaAStar.flux                                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfBuscaBinaria.flux                                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfBuscaDijkstra.flux                                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfBuscaEmLargura.flux                                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfBuscaEmProfundidade.flux                                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfBuscaSequencial.flux                                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfCalculadoraExecutar.flux                                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfChar.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 3

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfComments.flux                                              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfComparison.flux                                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfComplexType.flux                                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfComptime.flux                                              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfContinue.flux                                              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfContract.flux                                              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfData.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfDataflow.flux                                              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfDatetime.flux                                              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfEmit.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 4

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfEnsure.flux                                                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfEnum.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfFail.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfFibonacci.flux                                             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfFloat.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfFloatType.flux                                             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfFunction.flux                                              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfFunctionReturn.flux                                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfFvmClient.flux                                             |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfHardwareDetection.flux                                     |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |

#### Tabela de conformidade — página 5

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfImpl.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfImut.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfIn.flux                                                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfInfinite.flux                                              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfInfiniteFor.flux                                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfInfiniteWhile.flux                                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfInput.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfInteger.flux                                               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfIntType.flux                                               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfKeep.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 6

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfLineContinuationDelimiters.flux                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfLineContinuationOperators.flux                             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfList.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfLogical.flux                                               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfMap.flux                                                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfMatch.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfMeta.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfMove.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfMut.flux                                                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfNice.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 7

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfNone.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfOf.flux                                                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfOp.flux                                                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfPrint.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfProgram.flux                                               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRangeSlice.flux                                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRoute.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRouteDefault.flux                                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRouteIf.flux                                               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRouteLogical.flux                                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 8

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfRouteMembership.flux                                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRouteNumeric.flux                                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRouteSubjects.flux                                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfScalar.flux                                                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSet.flux                                                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfShortCircuit.flux                                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSlices.flux                                                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortBitonic.flux                                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortBogo.flux                                              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortBubble.flux                                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 9

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfSortComb.flux                                              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortGnome.flux                                             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortHeap.flux                                              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortInsertion.flux                                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortMerge.flux                                             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortMergeBottomUp.flux                                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortMergeTopDown.flux                                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortOddEven.flux                                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortPancake.flux                                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortQuick.flux                                             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 10

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfSortRadix.flux                                             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortSelection.flux                                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortShaker.flux                                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortShell.flux                                             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSortStooge.flux                                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSpawn.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSpecialTypes.flux                                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSplitJoin.flux                                             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfSpy.flux                                                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfString.flux                                                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 11

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfStringInterpolation.flux                                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfStringType.flux                                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfStruct.flux                                                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfStructuredErrors.flux                                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfTensor.flux                                                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUnderscore.flux                                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUnsafe.flux                                                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUse.flux                                                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseArchiveStdLib_ArchiveManagementContract.flux            |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseCharStdLib_CharAsciiContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 12

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseCharStdLib_CharClassificationContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCharStdLib_CharCompareContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCharStdLib_CharHexContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCharStdLib_CharTransformContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCharStdLib_CharUtilityContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressBzip2Contract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressDeflateContract.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressGzipContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressInspectionContract.flux          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressLzmaContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 13

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseCompressStdLib_CompressXzContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressZlibContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressZstdContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertBaseContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertComplexContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertEncodingContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertNumericContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertParsingContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertStringContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeCompareContract.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 14

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseDateTimeStdLib_DateTimeDateContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeFormatContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeMonotonicContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeTimeContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeTimeZoneContract.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDbStdLib_DbColumnContract.flux                          |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseDbStdLib_DbDocContract.flux                             |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseDbStdLib_DbGraphContract.flux                           |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseDbStdLib_DbKvContract.flux                              |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseDbStdLib_DbSqlContract.flux                             |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |

#### Tabela de conformidade — página 15

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseDbStdLib_DbValidationContract.flux                      |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseDbStdLib_DbVectorContract.flux                          |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseDbStdLib_WithIoInspection.flux                          |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseDebugStdLib_DebugAssertContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugDiffContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugFilterContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugInspectContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugLoggingContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugPipelineContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugProfileContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 16

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseDebugStdLib_DebugStateContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDslStdLib_DslAsmContract.flux                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDslStdLib_DslAstContract.flux                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDslStdLib_DslExecutionContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDslStdLib_DslLexerContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDslStdLib_DslParserContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDslStdLib_DslSandboxContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDslStdLib_LogoDsl.flux                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDslStdLib_UserDslFolder.flux                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFileSignatureStdLib_FileAuthSignatureContract.flux      |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |

#### Tabela de conformidade — página 17

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseFileSignatureStdLib_FileDirectorySignatureContract.flux |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseFileSignatureStdLib_FileFormatSignatureContract.flux    |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseFileSignatureStdLib_FileHashSignatureContract.flux      |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseFinStdLib_FinAmortizationContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinComparisonContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinDecimalContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinDepreciationContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinFormatContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinRateContract.flux                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinTimeValueOfMoneyContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 18

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseFormatStdLib_FormatCsvContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFormatStdLib_FormatEncodingContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFormatStdLib_FormatJsonContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFormatStdLib_FormatTomlContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFormatStdLib_FormatYamlContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFsmStdLib_FsmAuditContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFsmStdLib_FsmDefinitionContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFsmStdLib_FsmExecutionContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFsmStdLib_FsmExportContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFsmStdLib_FsmQueryContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 19

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseGfxStdLib_GfxCameraContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxCollisionContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxColorContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxConstantsContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxInputContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxOpticsPhysicsContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxPrimitivesContract.flux                    |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseGfxStdLib_GfxStateContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxTextureContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGraphPlotStdLib_CurvilinearCoords.flux                  |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |

#### Tabela de conformidade — página 20

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseGraphPlotStdLib_Distribution.flux                       |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseGraphPlotStdLib_EngineeringControl.flux                 |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseGraphPlotStdLib_InteractiveDemo.flux                    |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseGraphPlotStdLib_SurfaceAndFields.flux                   |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseGuiStdLib_CanvasButtons.flux                            |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseGuiStdLib_GuiConstantsContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiLayoutContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiScrollAreaContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiStateContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiThemeContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 21

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseGuiStdLib_GuiWidgetBasicContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiWidgetButtonContract.flux                  |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseGuiStdLib_GuiWidgetInputContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiWidgetSliderContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseHashStdLib_HashChecksumContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseHashStdLib_HashCryptoContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseHashStdLib_HashDistributedContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseHashStdLib_HashIntegerContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseHashStdLib_HashSecurityContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseIoStdLib_IoArchiveContract.flux                         |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |

#### Tabela de conformidade — página 22

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseIoStdLib_IoBinaryFileContract.flux                      |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseIoStdLib_IoDirectoryContract.flux                       |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseIoStdLib_IoFileContract.flux                            |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseIoStdLib_IoFileInspectionContract.flux                  |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseIoStdLib_IoFileLineContract.flux                        |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseIoStdLib_IoInputContract.flux                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseIoStdLib_IoPathContract.flux                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseIoStdLib_IoPrintContract.flux                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixAdvancedDecompositionContract.flux   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixDecompositionContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 23

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseLinAlgStdLib_MatrixEigenContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixEigenvectors.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixFactoryContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixQRContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixSVDContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_Tensor3x3x3.flux                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorArithmeticContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorCoreContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorEinsumContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorElementwiseContract.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 24

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseLinAlgStdLib_TensorMathContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorMultilinearContract.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorReductionContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorStridesContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorTransformContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_VectorGeometryContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListAccessContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListAggregateContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListBasicContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListCombinatorContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 25

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseListStdLib_ListMutationContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListSearchContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListSelectionContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListTransformContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListUtilityContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelAlignmentContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelBitInspectionContract.flux       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelBitwiseContract.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelBlockMemoryContract.flux         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelBufferContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 26

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseLowLevelStdLib_LowLevelConstantsContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelEndiannessContract.flux          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelMemoryAccessContract.flux        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelShiftRotateContract.flux         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapAccessContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapAggregateContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapBasicContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapEntryContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapMutationContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapRelationContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 27

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseMapStdLib_MapSearchContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapSelectionContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapTransformContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapUtilityContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_AngleConversionContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_BasicArithmeticContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_CombinatoricsContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_ExponentialLogContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_FloatElementaryContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_HyperbolicContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 28

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseMathStdLib_MathConstantsContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_RootsAndRoundingContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_SpecialFunctionsContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_TrigonometryContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseNativeGfxStdLib_CanvasButtons.flux                      |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseNativeGfxStdLib_InteractiveDemo.flux                    |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseNetStdLib_NetHttpContract.flux                          |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseNetStdLib_NetIpContract.flux                            |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseNetStdLib_NetSocketContract.flux                        |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseNetStdLib_NetUrlContract.flux                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 29

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseOoStdlib_EncapsulamentoImutabilidadeCampos.flux         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdlib_EncapsulamentoModuloAgente.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdlib_HerancaComportamentoContratos.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdlib_HerancaDadosComposicao.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdLib_OoCastingContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdLib_OoDispatchContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdLib_OoIntrospectionContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdLib_OoLifecycleContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdLib_OoValidationContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdlib_PolimorfismoDinamico.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 30

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseOoStdlib_PolimorfismoEstaticoCompilacao.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOsStdLib_OsEnvContract.flux                             |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseOsStdLib_OsInfoContract.flux                            |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseOsStdLib_OsProcessContract.flux                         |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseOsStdLib_OsSystemContract.flux                          |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUsePhysStdLib_PhysAstrophysicsContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysConstantsContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysDynamicsContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysElectromagnetismContract.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysEnergyContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 31

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUsePhysStdLib_PhysKinematicsContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysQuantumRelativityContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysRigidBody2DContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysThermodynamicsAndWavesContract.flux      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRandomStdLib_RandomDistributionContract.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRandomStdLib_RandomGeneratorContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRandomStdLib_RandomSequenceContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRandomStdLib_RandomUtilityContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexCaptureContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexPresetContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 32

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseRegexStdLib_RegexSearchContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexTransformContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexUtilityContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRuntimeStdLib_RuntimeControlContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRuntimeStdLib_RuntimeHostContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRuntimeStdLib_RuntimeMemoryContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRuntimeStdLib_RuntimeTypeContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetAccessContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetAggregateContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetAlgebraContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 33

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseSetStdLib_SetBasicContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetMutationContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetRelationContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetSearchContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetSelectionContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetTransformContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetUtilityContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSimdStdLib_SimdMaskContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSimdStdLib_SimdMatrixContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSimdStdLib_SimdVectorArithmeticContract.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 34

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseSimdStdLib_SimdVectorReductionContract.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatCentralTendencyContract.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatCorrelationContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatDispersionContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatDistributionContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatInferenceContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatOrderAndQuantilesContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatShapeContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatSummaryContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringAccessContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 35

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseStringStdLib_StringBasicContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringMutationContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringSearchContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringSelectionContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringTransformContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringUtilityContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringValidationContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStructStdLib_StructConversionContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStructStdLib_StructCoreContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStructStdLib_StructIntrospectionContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 36

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseStructStdLib_StructMemoryContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicCalculusContract.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicCoreContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicFormatContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicMatrixContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicPolyContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicSolverContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicSubstitutionContract.flux        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicTransformContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicValidationContract.flux          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 37

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseThreadStdLib_ThreadChannelContract.flux                 |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseThreadStdLib_ThreadLifecycleContract.flux               |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseThreadStdLib_ThreadSyncContract.flux                    |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |
| ExampleOfUseThreadStdLib_ThreadSystemContract.flux                  |   ✅    |    ✅❌     |    ✅❌     |    ✅❌     |     ✅✅     |     ✅     |   ❌    |

### 🧪 Testes de Diagnósticos e Erros (Negativos)

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfError_IMP201_ModuleNotFound.flux                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_LEX001_InvalidHashComment.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_OWN501_CannotMutateImmutable.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_OWN505_CollectionCannotBeImmutable.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_RT701_DivisionByZero.flux                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_RT706_MathLogDomain.flux                             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_RT707_MathSqrtNegative.flux                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_SEM303_UndefinedIdentifier.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_SYN100_UnexpectedToken.flux                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_SYN150_TensorRequiresShape.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_SYN160_ListRequiresOfType.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_SYN161_SetRequiresOfType.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_TYP401_ExpectIntGotFloat.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_TYP402_ExpectIntGotComplex.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_TYP411_ExpectComplexGotInt.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfError_TYP413_ExpectComplexGotString.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

## 📈 Relatório Sintético Consolidado (Interno vs. Externo)

- **Perfil dos Módulos**: `338` módulos WASI puros | `42` módulos com import host `flux_host.call`

| Verificação | Total Geral | Apenas WASI Puros |
| :--- | ---: | ---: |
| IN (referência AST) | ✅ `380/380` | ✅ `338/338` |
| Wasm 1.0 — VM Interna TheFlux (Was1Vm) | ✅ `380/380` | ✅ `338/338` |
| Wasm 1.0 — Executores Externos (wasmer + node) | ❌ `338/380` | ✅ `338/338` |
| Wasm 2.0 — VM Interna TheFlux (Was2Vm) | ✅ `380/380` | ✅ `338/338` |
| Wasm 2.0 — Executores Externos (wasmer + node) | ❌ `338/380` | ✅ `338/338` |
| Wasm 3.0 — VM Interna TheFlux (Was3Vm) | ✅ `380/380` | ✅ `338/338` |
| Wasm 3.0 — Executores Externos (wasmer + node) | ❌ `338/380` | ✅ `338/338` |
| WABT 1.0 — Validação Externa (wat2wasm + wasm-validate) | ✅ `380/380` | ✅ `338/338` |
| WABT 2.0 — Validação Externa (wat2wasm + wasm-validate) | ✅ `380/380` | ✅ `338/338` |
| wasm-tools 3.0 — Validação Externa (parse .wat + validate .wasm) | ✅ `380/380` | ✅ `338/338` |

#### Categorias de Divergências / Evidências

| Categoria | Ocorrências |
| :--- | ---: |
| `HOST_ABI_UNSUPPORTED` | 126 |

## 📊 Relatório de Regressão vs Baseline Fixa

- **Baseline de referência (fixa):** `examples/00_Standarts/compliance_WASMER_CA00.md`
- **Relatório atual:** `examples/00_Standarts/compliance_WASMER_CA01.md`

| Métrica | Baseline 00 | Atual 01 | Delta |
| :--- | ---: | ---: | ---: |
| `in` | 379/379 | 380/380 | +1 |
| `int/ext 1.0` | 338/379 | 338/380 | = |
| `int/ext 2.0` | 338/379 | 338/380 | = |
| `int/ext 3.0` | 338/379 | 338/380 | = |
| `wabt 1.0/2.0` | 379/379 | 380/380 | +1 |
| `wtools 3.0` | 379/379 | 380/380 | +1 |
| `result` | 338/379 | 338/380 | = |

### ❌ Regressões Detectadas (✅ → ❌): 0

Nenhuma regressão detectada em relação à baseline `examples/00_Standarts/compliance_WASMER_CA00.md`.

### ✅ Melhorias Detectadas (❌ → ✅): 0

Nenhuma melhoria pontual em relação à baseline.

### 📂 Diferenças de Conjunto de Arquivos vs Baseline

- **Adicionados (1):** `CA:ExampleOfHardwareDetection.flux`

## 🔍 Detalhamento de Erros e Evidências (126 ocorrência(s))

1. **[CA] `ExampleOfFvmClient.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
2. **[CA] `ExampleOfFvmClient.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
3. **[CA] `ExampleOfFvmClient.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
4. **[CA] `ExampleOfHardwareDetection.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
5. **[CA] `ExampleOfHardwareDetection.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
6. **[CA] `ExampleOfHardwareDetection.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
7. **[CA] `ExampleOfUseArchiveStdLib_ArchiveManagementContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
8. **[CA] `ExampleOfUseArchiveStdLib_ArchiveManagementContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
9. **[CA] `ExampleOfUseArchiveStdLib_ArchiveManagementContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
10. **[CA] `ExampleOfUseDbStdLib_DbColumnContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
11. **[CA] `ExampleOfUseDbStdLib_DbColumnContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
12. **[CA] `ExampleOfUseDbStdLib_DbColumnContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
13. **[CA] `ExampleOfUseDbStdLib_DbDocContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
14. **[CA] `ExampleOfUseDbStdLib_DbDocContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
15. **[CA] `ExampleOfUseDbStdLib_DbDocContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
16. **[CA] `ExampleOfUseDbStdLib_DbGraphContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
17. **[CA] `ExampleOfUseDbStdLib_DbGraphContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
18. **[CA] `ExampleOfUseDbStdLib_DbGraphContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
19. **[CA] `ExampleOfUseDbStdLib_DbKvContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
20. **[CA] `ExampleOfUseDbStdLib_DbKvContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
21. **[CA] `ExampleOfUseDbStdLib_DbKvContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
22. **[CA] `ExampleOfUseDbStdLib_DbSqlContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
23. **[CA] `ExampleOfUseDbStdLib_DbSqlContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
24. **[CA] `ExampleOfUseDbStdLib_DbSqlContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
25. **[CA] `ExampleOfUseDbStdLib_DbValidationContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
26. **[CA] `ExampleOfUseDbStdLib_DbValidationContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
27. **[CA] `ExampleOfUseDbStdLib_DbValidationContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
28. **[CA] `ExampleOfUseDbStdLib_DbVectorContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
29. **[CA] `ExampleOfUseDbStdLib_DbVectorContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
30. **[CA] `ExampleOfUseDbStdLib_DbVectorContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
31. **[CA] `ExampleOfUseDbStdLib_WithIoInspection.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
32. **[CA] `ExampleOfUseDbStdLib_WithIoInspection.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
33. **[CA] `ExampleOfUseDbStdLib_WithIoInspection.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
34. **[CA] `ExampleOfUseFileSignatureStdLib_FileAuthSignatureContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
35. **[CA] `ExampleOfUseFileSignatureStdLib_FileAuthSignatureContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
36. **[CA] `ExampleOfUseFileSignatureStdLib_FileAuthSignatureContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
37. **[CA] `ExampleOfUseFileSignatureStdLib_FileDirectorySignatureContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
38. **[CA] `ExampleOfUseFileSignatureStdLib_FileDirectorySignatureContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
39. **[CA] `ExampleOfUseFileSignatureStdLib_FileDirectorySignatureContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
40. **[CA] `ExampleOfUseFileSignatureStdLib_FileFormatSignatureContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
41. **[CA] `ExampleOfUseFileSignatureStdLib_FileFormatSignatureContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
42. **[CA] `ExampleOfUseFileSignatureStdLib_FileFormatSignatureContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
43. **[CA] `ExampleOfUseFileSignatureStdLib_FileHashSignatureContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
44. **[CA] `ExampleOfUseFileSignatureStdLib_FileHashSignatureContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
45. **[CA] `ExampleOfUseFileSignatureStdLib_FileHashSignatureContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
46. **[CA] `ExampleOfUseGfxStdLib_GfxPrimitivesContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
47. **[CA] `ExampleOfUseGfxStdLib_GfxPrimitivesContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
48. **[CA] `ExampleOfUseGfxStdLib_GfxPrimitivesContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
49. **[CA] `ExampleOfUseGraphPlotStdLib_CurvilinearCoords.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
50. **[CA] `ExampleOfUseGraphPlotStdLib_CurvilinearCoords.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
51. **[CA] `ExampleOfUseGraphPlotStdLib_CurvilinearCoords.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
52. **[CA] `ExampleOfUseGraphPlotStdLib_Distribution.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
53. **[CA] `ExampleOfUseGraphPlotStdLib_Distribution.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
54. **[CA] `ExampleOfUseGraphPlotStdLib_Distribution.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
55. **[CA] `ExampleOfUseGraphPlotStdLib_EngineeringControl.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
56. **[CA] `ExampleOfUseGraphPlotStdLib_EngineeringControl.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
57. **[CA] `ExampleOfUseGraphPlotStdLib_EngineeringControl.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
58. **[CA] `ExampleOfUseGraphPlotStdLib_InteractiveDemo.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
59. **[CA] `ExampleOfUseGraphPlotStdLib_InteractiveDemo.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
60. **[CA] `ExampleOfUseGraphPlotStdLib_InteractiveDemo.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
61. **[CA] `ExampleOfUseGraphPlotStdLib_SurfaceAndFields.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
62. **[CA] `ExampleOfUseGraphPlotStdLib_SurfaceAndFields.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
63. **[CA] `ExampleOfUseGraphPlotStdLib_SurfaceAndFields.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
64. **[CA] `ExampleOfUseGuiStdLib_CanvasButtons.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
65. **[CA] `ExampleOfUseGuiStdLib_CanvasButtons.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
66. **[CA] `ExampleOfUseGuiStdLib_CanvasButtons.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
67. **[CA] `ExampleOfUseGuiStdLib_GuiWidgetButtonContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
68. **[CA] `ExampleOfUseGuiStdLib_GuiWidgetButtonContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
69. **[CA] `ExampleOfUseGuiStdLib_GuiWidgetButtonContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
70. **[CA] `ExampleOfUseIoStdLib_IoArchiveContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
71. **[CA] `ExampleOfUseIoStdLib_IoArchiveContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
72. **[CA] `ExampleOfUseIoStdLib_IoArchiveContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
73. **[CA] `ExampleOfUseIoStdLib_IoBinaryFileContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
74. **[CA] `ExampleOfUseIoStdLib_IoBinaryFileContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
75. **[CA] `ExampleOfUseIoStdLib_IoBinaryFileContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
76. **[CA] `ExampleOfUseIoStdLib_IoDirectoryContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
77. **[CA] `ExampleOfUseIoStdLib_IoDirectoryContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
78. **[CA] `ExampleOfUseIoStdLib_IoDirectoryContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
79. **[CA] `ExampleOfUseIoStdLib_IoFileContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
80. **[CA] `ExampleOfUseIoStdLib_IoFileContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
81. **[CA] `ExampleOfUseIoStdLib_IoFileContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
82. **[CA] `ExampleOfUseIoStdLib_IoFileInspectionContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
83. **[CA] `ExampleOfUseIoStdLib_IoFileInspectionContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
84. **[CA] `ExampleOfUseIoStdLib_IoFileInspectionContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
85. **[CA] `ExampleOfUseIoStdLib_IoFileLineContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
86. **[CA] `ExampleOfUseIoStdLib_IoFileLineContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
87. **[CA] `ExampleOfUseIoStdLib_IoFileLineContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
88. **[CA] `ExampleOfUseNativeGfxStdLib_CanvasButtons.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
89. **[CA] `ExampleOfUseNativeGfxStdLib_CanvasButtons.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
90. **[CA] `ExampleOfUseNativeGfxStdLib_CanvasButtons.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
91. **[CA] `ExampleOfUseNativeGfxStdLib_InteractiveDemo.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
92. **[CA] `ExampleOfUseNativeGfxStdLib_InteractiveDemo.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
93. **[CA] `ExampleOfUseNativeGfxStdLib_InteractiveDemo.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
94. **[CA] `ExampleOfUseNetStdLib_NetHttpContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
95. **[CA] `ExampleOfUseNetStdLib_NetHttpContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
96. **[CA] `ExampleOfUseNetStdLib_NetHttpContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
97. **[CA] `ExampleOfUseNetStdLib_NetIpContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
98. **[CA] `ExampleOfUseNetStdLib_NetIpContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
99. **[CA] `ExampleOfUseNetStdLib_NetIpContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
100. **[CA] `ExampleOfUseNetStdLib_NetSocketContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
101. **[CA] `ExampleOfUseNetStdLib_NetSocketContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
102. **[CA] `ExampleOfUseNetStdLib_NetSocketContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
103. **[CA] `ExampleOfUseOsStdLib_OsEnvContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
104. **[CA] `ExampleOfUseOsStdLib_OsEnvContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
105. **[CA] `ExampleOfUseOsStdLib_OsEnvContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
106. **[CA] `ExampleOfUseOsStdLib_OsInfoContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
107. **[CA] `ExampleOfUseOsStdLib_OsInfoContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
108. **[CA] `ExampleOfUseOsStdLib_OsInfoContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
109. **[CA] `ExampleOfUseOsStdLib_OsProcessContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
110. **[CA] `ExampleOfUseOsStdLib_OsProcessContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
111. **[CA] `ExampleOfUseOsStdLib_OsProcessContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
112. **[CA] `ExampleOfUseOsStdLib_OsSystemContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
113. **[CA] `ExampleOfUseOsStdLib_OsSystemContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
114. **[CA] `ExampleOfUseOsStdLib_OsSystemContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
115. **[CA] `ExampleOfUseThreadStdLib_ThreadChannelContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
116. **[CA] `ExampleOfUseThreadStdLib_ThreadChannelContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
117. **[CA] `ExampleOfUseThreadStdLib_ThreadChannelContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
118. **[CA] `ExampleOfUseThreadStdLib_ThreadLifecycleContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
119. **[CA] `ExampleOfUseThreadStdLib_ThreadLifecycleContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
120. **[CA] `ExampleOfUseThreadStdLib_ThreadLifecycleContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
121. **[CA] `ExampleOfUseThreadStdLib_ThreadSyncContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
122. **[CA] `ExampleOfUseThreadStdLib_ThreadSyncContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
123. **[CA] `ExampleOfUseThreadStdLib_ThreadSyncContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
124. **[CA] `ExampleOfUseThreadStdLib_ThreadSystemContract.flux`** (`Wasm 1.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
125. **[CA] `ExampleOfUseThreadStdLib_ThreadSystemContract.flux`** (`Wasm 2.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`
126. **[CA] `ExampleOfUseThreadStdLib_ThreadSystemContract.flux`** (`Wasm 3.0 — Executores Externos (wasmer + node)`): `HOST_ABI_UNSUPPORTED` — `[wasmer] error: Spawn failed ╰─▶ 1: Failed to create the instance - Error while importing "flux_host"."call": unknown import. Expected Function(Funct`

## ℹ️ Ressalva Arquitetural — `HOST_ABI_UNSUPPORTED` (`"flux_host"."call"`)

> [!NOTE]
> Os **42 arquivo(s)** listados abaixo dependem do import proprietário `"flux_host"."call"` (DB, GUI, GFX, Net, Thread, OS/Process, Archive, FileSignature e I/O nativo), que não faz parte da especificação WASI padrão (`wasi_snapshot_preview1`) de executores externos standalone (`wasmer`, `node`). Por isso, **não representam falhas de conformidade Wasm/WASI**: sua validação de formato/especificação (`WABT 1.0/2.0` e `wasm-tools 3.0`) e sua execução completa com bridge nativo (`fluxwas.exe`) são certificadas pelo script **`examples/01_compliance_all.py`**.

- **[CA]** `ExampleOfFvmClient.flux`
- **[CA]** `ExampleOfHardwareDetection.flux`
- **[CA]** `ExampleOfUseArchiveStdLib_ArchiveManagementContract.flux`
- **[CA]** `ExampleOfUseDbStdLib_DbColumnContract.flux`
- **[CA]** `ExampleOfUseDbStdLib_DbDocContract.flux`
- **[CA]** `ExampleOfUseDbStdLib_DbGraphContract.flux`
- **[CA]** `ExampleOfUseDbStdLib_DbKvContract.flux`
- **[CA]** `ExampleOfUseDbStdLib_DbSqlContract.flux`
- **[CA]** `ExampleOfUseDbStdLib_DbValidationContract.flux`
- **[CA]** `ExampleOfUseDbStdLib_DbVectorContract.flux`
- **[CA]** `ExampleOfUseDbStdLib_WithIoInspection.flux`
- **[CA]** `ExampleOfUseFileSignatureStdLib_FileAuthSignatureContract.flux`
- **[CA]** `ExampleOfUseFileSignatureStdLib_FileDirectorySignatureContract.flux`
- **[CA]** `ExampleOfUseFileSignatureStdLib_FileFormatSignatureContract.flux`
- **[CA]** `ExampleOfUseFileSignatureStdLib_FileHashSignatureContract.flux`
- **[CA]** `ExampleOfUseGfxStdLib_GfxPrimitivesContract.flux`
- **[CA]** `ExampleOfUseGraphPlotStdLib_CurvilinearCoords.flux`
- **[CA]** `ExampleOfUseGraphPlotStdLib_Distribution.flux`
- **[CA]** `ExampleOfUseGraphPlotStdLib_EngineeringControl.flux`
- **[CA]** `ExampleOfUseGraphPlotStdLib_InteractiveDemo.flux`
- **[CA]** `ExampleOfUseGraphPlotStdLib_SurfaceAndFields.flux`
- **[CA]** `ExampleOfUseGuiStdLib_CanvasButtons.flux`
- **[CA]** `ExampleOfUseGuiStdLib_GuiWidgetButtonContract.flux`
- **[CA]** `ExampleOfUseIoStdLib_IoArchiveContract.flux`
- **[CA]** `ExampleOfUseIoStdLib_IoBinaryFileContract.flux`
- **[CA]** `ExampleOfUseIoStdLib_IoDirectoryContract.flux`
- **[CA]** `ExampleOfUseIoStdLib_IoFileContract.flux`
- **[CA]** `ExampleOfUseIoStdLib_IoFileInspectionContract.flux`
- **[CA]** `ExampleOfUseIoStdLib_IoFileLineContract.flux`
- **[CA]** `ExampleOfUseNativeGfxStdLib_CanvasButtons.flux`
- **[CA]** `ExampleOfUseNativeGfxStdLib_InteractiveDemo.flux`
- **[CA]** `ExampleOfUseNetStdLib_NetHttpContract.flux`
- **[CA]** `ExampleOfUseNetStdLib_NetIpContract.flux`
- **[CA]** `ExampleOfUseNetStdLib_NetSocketContract.flux`
- **[CA]** `ExampleOfUseOsStdLib_OsEnvContract.flux`
- **[CA]** `ExampleOfUseOsStdLib_OsInfoContract.flux`
- **[CA]** `ExampleOfUseOsStdLib_OsProcessContract.flux`
- **[CA]** `ExampleOfUseOsStdLib_OsSystemContract.flux`
- **[CA]** `ExampleOfUseThreadStdLib_ThreadChannelContract.flux`
- **[CA]** `ExampleOfUseThreadStdLib_ThreadLifecycleContract.flux`
- **[CA]** `ExampleOfUseThreadStdLib_ThreadSyncContract.flux`
- **[CA]** `ExampleOfUseThreadStdLib_ThreadSystemContract.flux`
