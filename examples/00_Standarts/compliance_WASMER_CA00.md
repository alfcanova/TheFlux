# 📊 Comparativo WebAssembly Interno vs. Executores Externos (`compliance_wasmer.py`)

> **Status**: Concluído (396/396 arquivos) | **Atualizado em**: `2026-12-30 14:13:09` (início `2026-12-30 13:37:29`)
> **Suítes**: `examples/Canon/`
> **VM Interna**: `D:\Projetos\TheFlux\bin\fluxwas.exe`
> **Validadores/Executores Externos**: wasmer=`D:\Projetos\TheFlux\vendor\wasmer-7.6.0\bin\wasmer.exe` | node=`C:\Program Files\nodejs\node.EXE` | wat2wasm=`D:\Projetos\TheFlux\vendor\wabt-1.0.42\bin\wat2wasm.exe` | wasm-validate=`D:\Projetos\TheFlux\vendor\wabt-1.0.42\bin\wasm-validate.exe` | wasm-tools=`D:\Projetos\TheFlux\vendor\wasm-tools-1.264.0\wasm-tools.exe`
> **Colunas**: `in` | `int/ext 1.0`, `2.0`, `3.0` (1º VM interna TheFlux, 2º `wasmer` + `node` WASI) | `wabt 1.0/2.0` (1º WABT 1.0, 2º WABT 2.0) | `result` (`✅` se habilitados verdes, `🟦` se não habilitado)

## 📦 Suíte CA: Canon (Linguagem & Standard Library) (396/396)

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
| ExampleOfFvmClient.flux                                             |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfHardwareDetection.flux                                     |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |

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
| ExampleOfLowLevelFfiAndStructs.flux                                 |   ✅    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   ✅    |
| ExampleOfMap.flux                                                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfMatch.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfMeta.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfMove.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfMut.flux                                                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 7

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfNice.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfNone.flux                                                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfOf.flux                                                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfOp.flux                                                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfPolyglotAsm.flux                                           |   🟦    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   🟦    |
| ExampleOfPolyglotCuda.flux                                          |   ✅    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   ✅    |
| ExampleOfPolyglotExternalFile.flux                                  |   ✅    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   ✅    |
| ExampleOfPolyglotFortran.flux                                       |   ✅    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   ✅    |
| ExampleOfPolyglotGo.flux                                            |   ✅    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   ✅    |
| ExampleOfPolyglotIntegration.flux                                   |   ✅    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   ✅    |

#### Tabela de conformidade — página 8

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfPolyglotNasm.flux                                          |   ✅    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   ✅    |
| ExampleOfPolyglotPascal.flux                                        |   ✅    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   ✅    |
| ExampleOfPolyglotPython.flux                                        |   ✅    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   ✅    |
| ExampleOfPrint.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfProgram.flux                                               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRangeSlice.flux                                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRoute.flux                                                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRouteDefault.flux                                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRouteIf.flux                                               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfRouteLogical.flux                                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 9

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

#### Tabela de conformidade — página 10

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

#### Tabela de conformidade — página 11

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

#### Tabela de conformidade — página 12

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
| ExampleOfUseArchiveStdLib_ArchiveManagementContract.flux            |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseCharStdLib_CharAsciiContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 13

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

#### Tabela de conformidade — página 14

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

#### Tabela de conformidade — página 15

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseDateTimeStdLib_DateTimeDateContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeFormatContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeMonotonicContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeTimeContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeTimeZoneContract.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDbStdLib_DbColumnContract.flux                          |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDbStdLib_DbDocContract.flux                             |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDbStdLib_DbGraphContract.flux                           |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDbStdLib_DbKvContract.flux                              |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDbStdLib_DbSqlContract.flux                             |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 16

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseDbStdLib_DbValidationContract.flux                      |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDbStdLib_DbVectorContract.flux                          |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDbStdLib_WithIoInspection.flux                          |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugAssertContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugDiffContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugFilterContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugInspectContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugLoggingContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugPipelineContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugProfileContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 17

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
| ExampleOfUseFileSignatureStdLib_FileAuthSignatureContract.flux      |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 18

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseFileSignatureStdLib_FileDirectorySignatureContract.flux |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFileSignatureStdLib_FileFormatSignatureContract.flux    |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFileSignatureStdLib_FileHashSignatureContract.flux      |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinAmortizationContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinComparisonContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinDecimalContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinDepreciationContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinFormatContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinRateContract.flux                          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseFinStdLib_FinTimeValueOfMoneyContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 19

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

#### Tabela de conformidade — página 20

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseGfxStdLib_GfxCameraContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxCollisionContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxColorContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxConstantsContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxInputContract.flux                         |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxOpticsPhysicsContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxPrimitivesContract.flux                    |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxStateContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxTextureContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGraphPlotStdLib_CurvilinearCoords.flux                  |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 21

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseGraphPlotStdLib_Distribution.flux                       |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGraphPlotStdLib_EngineeringControl.flux                 |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGraphPlotStdLib_InteractiveDemo.flux                    |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGraphPlotStdLib_SurfaceAndFields.flux                   |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_CanvasButtons.flux                            |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiConstantsContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiLayoutContract.flux                        |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiScrollAreaContract.flux                    |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiStateContract.flux                         |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiThemeContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 22

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseGuiStdLib_GuiWidgetBasicContract.flux                   |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiWidgetButtonContract.flux                  |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiWidgetInputContract.flux                   |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiWidgetSliderContract.flux                  |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseHashStdLib_HashChecksumContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseHashStdLib_HashCryptoContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseHashStdLib_HashDistributedContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseHashStdLib_HashIntegerContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseHashStdLib_HashSecurityContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseIoStdLib_IoArchiveContract.flux                         |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 23

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseIoStdLib_IoBinaryFileContract.flux                      |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseIoStdLib_IoDirectoryContract.flux                       |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseIoStdLib_IoFileContract.flux                            |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseIoStdLib_IoFileInspectionContract.flux                  |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseIoStdLib_IoFileLineContract.flux                        |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseIoStdLib_IoInputContract.flux                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseIoStdLib_IoPathContract.flux                            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseIoStdLib_IoPrintContract.flux                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixAdvancedDecompositionContract.flux   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixDecompositionContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 24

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

#### Tabela de conformidade — página 25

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

#### Tabela de conformidade — página 26

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseListStdLib_ListMutationContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListSearchContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListSelectionContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListTransformContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseListStdLib_ListUtilityContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelAlignmentContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelAtomicsContract.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelBitInspectionContract.flux       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelBitwiseContract.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelBlockMemoryContract.flux         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 27

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseLowLevelStdLib_LowLevelBufferContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelConstantsContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelCpuIntrinsicContract.flux        |   ✅    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelEndiannessContract.flux          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelMemoryAccessContract.flux        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelPolyglotContract.flux            |   ✅    |    🟦🟦     |    🟦🟦     |    🟦🟦     |     🟦🟦     |     🟦     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelRawMemContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelShiftRotateContract.flux         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelTlsContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapAccessContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 28

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseMapStdLib_MapAggregateContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapBasicContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapEntryContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapMutationContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapRelationContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapSearchContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapSelectionContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapTransformContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMapStdLib_MapUtilityContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_AngleConversionContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 29

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseMathStdLib_BasicArithmeticContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_CombinatoricsContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_ExponentialLogContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_FloatElementaryContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_HyperbolicContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_MathConstantsContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_RootsAndRoundingContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_SpecialFunctionsContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseMathStdLib_TrigonometryContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseNativeGfxStdLib_CanvasButtons.flux                      |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 30

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseNativeGfxStdLib_InteractiveDemo.flux                    |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseNetStdLib_NetHttpContract.flux                          |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseNetStdLib_NetIpContract.flux                            |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseNetStdLib_NetSocketContract.flux                        |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseNetStdLib_NetUrlContract.flux                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdlib_EncapsulamentoImutabilidadeCampos.flux         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdlib_EncapsulamentoModuloAgente.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdlib_HerancaComportamentoContratos.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdlib_HerancaDadosComposicao.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdLib_OoCastingContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 31

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseOoStdLib_OoDispatchContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdLib_OoIntrospectionContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdLib_OoLifecycleContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdLib_OoValidationContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdlib_PolimorfismoDinamico.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOoStdlib_PolimorfismoEstaticoCompilacao.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOsStdLib_OsEnvContract.flux                             |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOsStdLib_OsInfoContract.flux                            |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOsStdLib_OsProcessContract.flux                         |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseOsStdLib_OsSystemContract.flux                          |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 32

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUsePhysStdLib_PhysAstrophysicsContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysConstantsContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysDynamicsContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysElectromagnetismContract.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysEnergyContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysKinematicsContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysQuantumRelativityContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysRigidBody2DContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysThermodynamicsAndWavesContract.flux      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRandomStdLib_RandomDistributionContract.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 33

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseRandomStdLib_RandomGeneratorContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRandomStdLib_RandomSequenceContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRandomStdLib_RandomUtilityContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexCaptureContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexPresetContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexSearchContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexTransformContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexUtilityContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRuntimeStdLib_RuntimeControlContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRuntimeStdLib_RuntimeHostContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 34

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseRuntimeStdLib_RuntimeMemoryContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseRuntimeStdLib_RuntimeTypeContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetAccessContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetAggregateContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetAlgebraContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetBasicContract.flux                         |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetMutationContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetRelationContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetSearchContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetSelectionContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 35

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseSetStdLib_SetTransformContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSetStdLib_SetUtilityContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSimdStdLib_SimdMaskContract.flux                        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSimdStdLib_SimdMatrixContract.flux                      |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSimdStdLib_SimdVectorArithmeticContract.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSimdStdLib_SimdVectorReductionContract.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatCentralTendencyContract.flux             |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatCorrelationContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatDispersionContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatDistributionContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 36

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseStatStdLib_StatInferenceContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatOrderAndQuantilesContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatShapeContract.flux                       |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStatStdLib_StatSummaryContract.flux                     |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringAccessContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringBasicContract.flux                   |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringMutationContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringSearchContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringSelectionContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringTransformContract.flux               |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 37

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseStringStdLib_StringUtilityContract.flux                 |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStringStdLib_StringValidationContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStructStdLib_StructConversionContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStructStdLib_StructCoreContract.flux                    |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStructStdLib_StructIntrospectionContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseStructStdLib_StructMemoryContract.flux                  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicCalculusContract.flux            |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicCoreContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicFormatContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicMatrixContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |

#### Tabela de conformidade — página 38

| arquivo                                                             |   in   | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result |
| ------------------------------------------------------------------- | ------ | ----------- | ----------- | ----------- | ------------ | ---------- | ------ |
| ExampleOfUseSymbolicStdLib_SymbolicPolyContract.flux                |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicSolverContract.flux              |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicSubstitutionContract.flux        |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicTransformContract.flux           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicValidationContract.flux          |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseThreadStdLib_ThreadChannelContract.flux                 |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseThreadStdLib_ThreadLifecycleContract.flux               |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseThreadStdLib_ThreadSyncContract.flux                    |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |
| ExampleOfUseThreadStdLib_ThreadSystemContract.flux                  |   ✅    |    ✅🟦     |    ✅🟦     |    ✅🟦     |     ✅✅     |     ✅     |   ✅    |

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
| ExampleOfError_SEM017_UnsafeRequired.flux                           |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |     ✅✅     |     ✅     |   ✅    |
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

- **Perfil dos Módulos**: `347` módulos WASI puros | `49` módulos com import host `flux_host.call`

| Verificação | Verdes (OK+🟦) | Aprovados | Reprovados | Não Hab. | Total | Taxa | Apenas WASI Puros | Status |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| IN (referência AST) | 396 | 395 | 0 | 1 | 396 | 100.00% | ✅ `347/347` | ✅ |
| Wasm 1.0 — VM Interna TheFlux (Was1Vm) | 396 | 384 | 0 | 12 | 396 | 100.00% | ✅ `347/347` | ✅ |
| Wasm 1.0 — Executores Externos (wasmer + node) | 396 | 335 | 0 | 61 | 396 | 100.00% | ✅ `347/347` | ✅ |
| Wasm 2.0 — VM Interna TheFlux (Was2Vm) | 396 | 384 | 0 | 12 | 396 | 100.00% | ✅ `347/347` | ✅ |
| Wasm 2.0 — Executores Externos (wasmer + node) | 396 | 335 | 0 | 61 | 396 | 100.00% | ✅ `347/347` | ✅ |
| Wasm 3.0 — VM Interna TheFlux (Was3Vm) | 396 | 384 | 0 | 12 | 396 | 100.00% | ✅ `347/347` | ✅ |
| Wasm 3.0 — Executores Externos (wasmer + node) | 396 | 335 | 0 | 61 | 396 | 100.00% | ✅ `347/347` | ✅ |
| WABT 1.0 — Validação Externa (wat2wasm + wasm-validate) | 396 | 384 | 0 | 12 | 396 | 100.00% | ✅ `347/347` | ✅ |
| WABT 2.0 — Validação Externa (wat2wasm + wasm-validate) | 396 | 384 | 0 | 12 | 396 | 100.00% | ✅ `347/347` | ✅ |
| wasm-tools 3.0 — Validação Externa (parse .wat + validate .wasm) | 396 | 384 | 0 | 12 | 396 | 100.00% | ✅ `347/347` | ✅ |

#### 🟦 Não Habilitados / Não Aplicáveis (61 arquivo(s) / 256 sub-check(s))

> **Nota (`HOST_ABI_UNSUPPORTED`)**: módulos com import proprietário `"flux_host"."call"` (DB, GUI, GFX, Net, Thread, OS/Process, Archive, FileSignature e I/O nativo) não fazem parte da especificação WASI standalone (`wasmer`/`node`); sua validação Wasm (`WABT`/`wasm-tools`) e execução com bridge nativo (`fluxwas.exe`) ocorrem em `examples/01_compliance_all.py`.

| Categoria | Arquivos | Sub-Checks (`🟦`) | Regra / Motivo |
| :--- | ---: | ---: | :--- |
| `HOST_ABI_UNSUPPORTED` | 49 | 147 | Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`) |
| `TARGET_UNSUPPORTED (POLY003)` | 8 | 72 | POLY003 - Unidades estrangeiras CUDA (nvcc) nativas nao sao suportadas em WebAssembly. |
| `TARGET_UNSUPPORTED (SEM018)` | 2 | 19 | SEM018 - inline "asm" requer compilacao nativa (--target llvm) e nao e suportado no interpretador AST. |
| `TARGET_UNSUPPORTED (SEM019)` | 2 | 18 | SEM019 - Chamadas FFI nativas (libc / kernel32 / POSIX) nao sao suportadas no sandbox WebAssembly. |

1. **[CA] `ExampleOfFvmClient.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
2. **[CA] `ExampleOfHardwareDetection.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
3. **[CA] `ExampleOfLowLevelFfiAndStructs.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (SEM019)` — SEM019 - Chamadas FFI nativas (libc / kernel32 / POSIX) nao sao suportadas no sandbox WebAssembly.
4. **[CA] `ExampleOfPolyglotAsm.flux`** (`in`): `TARGET_UNSUPPORTED (SEM018)` — SEM018 - inline "asm" requer compilacao nativa (--target llvm) e nao e suportado no interpretador AST.
5. **[CA] `ExampleOfPolyglotAsm.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (SEM018)` — SEM018 - inline "asm" requer instrucoes nativas da CPU host e nao e suportado no sandbox WebAssembly.
6. **[CA] `ExampleOfPolyglotCuda.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (POLY003)` — POLY003 - Unidades estrangeiras CUDA (nvcc) nativas nao sao suportadas em WebAssembly.
7. **[CA] `ExampleOfPolyglotExternalFile.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (POLY003)` — POLY003 - Unidades estrangeiras em arquivos C nativos nao sao suportadas em WebAssembly.
8. **[CA] `ExampleOfPolyglotFortran.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (POLY003)` — POLY003 - Unidades estrangeiras Fortran nativas nao sao suportadas em WebAssembly.
9. **[CA] `ExampleOfPolyglotGo.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (POLY003)` — POLY003 - Unidades estrangeiras Go (CGO) nativas nao sao suportadas em WebAssembly.
10. **[CA] `ExampleOfPolyglotIntegration.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (POLY003)` — POLY003 - Unidades estrangeiras nativas (C/C++/Rust/Zig) nao sao suportadas em WebAssembly.
11. **[CA] `ExampleOfPolyglotNasm.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (POLY003)` — POLY003 - Unidades estrangeiras NASM nativas nao sao suportadas em WebAssembly.
12. **[CA] `ExampleOfPolyglotPascal.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (POLY003)` — POLY003 - Unidades estrangeiras Pascal nativas nao sao suportadas em WebAssembly.
13. **[CA] `ExampleOfPolyglotPython.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (POLY003)` — POLY003 - Unidades estrangeiras Python (CPython) nativas nao sao suportadas em WebAssembly.
14. **[CA] `ExampleOfUseArchiveStdLib_ArchiveManagementContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
15. **[CA] `ExampleOfUseDbStdLib_DbColumnContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
16. **[CA] `ExampleOfUseDbStdLib_DbDocContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
17. **[CA] `ExampleOfUseDbStdLib_DbGraphContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
18. **[CA] `ExampleOfUseDbStdLib_DbKvContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
19. **[CA] `ExampleOfUseDbStdLib_DbSqlContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
20. **[CA] `ExampleOfUseDbStdLib_DbValidationContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
21. **[CA] `ExampleOfUseDbStdLib_DbVectorContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
22. **[CA] `ExampleOfUseDbStdLib_WithIoInspection.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
23. **[CA] `ExampleOfUseFileSignatureStdLib_FileAuthSignatureContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
24. **[CA] `ExampleOfUseFileSignatureStdLib_FileDirectorySignatureContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
25. **[CA] `ExampleOfUseFileSignatureStdLib_FileFormatSignatureContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
26. **[CA] `ExampleOfUseFileSignatureStdLib_FileHashSignatureContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
27. **[CA] `ExampleOfUseGfxStdLib_GfxInputContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
28. **[CA] `ExampleOfUseGfxStdLib_GfxPrimitivesContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
29. **[CA] `ExampleOfUseGraphPlotStdLib_CurvilinearCoords.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
30. **[CA] `ExampleOfUseGraphPlotStdLib_Distribution.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
31. **[CA] `ExampleOfUseGraphPlotStdLib_EngineeringControl.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
32. **[CA] `ExampleOfUseGraphPlotStdLib_InteractiveDemo.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
33. **[CA] `ExampleOfUseGraphPlotStdLib_SurfaceAndFields.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
34. **[CA] `ExampleOfUseGuiStdLib_CanvasButtons.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
35. **[CA] `ExampleOfUseGuiStdLib_GuiLayoutContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
36. **[CA] `ExampleOfUseGuiStdLib_GuiScrollAreaContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
37. **[CA] `ExampleOfUseGuiStdLib_GuiStateContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
38. **[CA] `ExampleOfUseGuiStdLib_GuiWidgetBasicContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
39. **[CA] `ExampleOfUseGuiStdLib_GuiWidgetButtonContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
40. **[CA] `ExampleOfUseGuiStdLib_GuiWidgetInputContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
41. **[CA] `ExampleOfUseGuiStdLib_GuiWidgetSliderContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
42. **[CA] `ExampleOfUseIoStdLib_IoArchiveContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
43. **[CA] `ExampleOfUseIoStdLib_IoBinaryFileContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
44. **[CA] `ExampleOfUseIoStdLib_IoDirectoryContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
45. **[CA] `ExampleOfUseIoStdLib_IoFileContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
46. **[CA] `ExampleOfUseIoStdLib_IoFileInspectionContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
47. **[CA] `ExampleOfUseIoStdLib_IoFileLineContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
48. **[CA] `ExampleOfUseLowLevelStdLib_LowLevelCpuIntrinsicContract.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (SEM018)` — SEM018 - Intrinsicos de hardware CPU (CPUID/RDTSC/PAUSE) nao sao suportados no sandbox WebAssembly.
49. **[CA] `ExampleOfUseLowLevelStdLib_LowLevelPolyglotContract.flux`** (`int_1.0`, `ext_1.0`, `int_2.0`, `ext_2.0`, `int_3.0`, `ext_3.0`, `wabt_1.0`, `wabt_2.0`, `wt_3.0`): `TARGET_UNSUPPORTED (SEM019)` — SEM019 - Carga dinamica de bibliotecas compartilhadas (dlopen / LoadLibrary) nao e suportada em WebAssembly.
50. **[CA] `ExampleOfUseNativeGfxStdLib_CanvasButtons.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
51. **[CA] `ExampleOfUseNativeGfxStdLib_InteractiveDemo.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
52. **[CA] `ExampleOfUseNetStdLib_NetHttpContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
53. **[CA] `ExampleOfUseNetStdLib_NetIpContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
54. **[CA] `ExampleOfUseNetStdLib_NetSocketContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
55. **[CA] `ExampleOfUseOsStdLib_OsEnvContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
56. **[CA] `ExampleOfUseOsStdLib_OsInfoContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
57. **[CA] `ExampleOfUseOsStdLib_OsProcessContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
58. **[CA] `ExampleOfUseOsStdLib_OsSystemContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
59. **[CA] `ExampleOfUseThreadStdLib_ThreadChannelContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
60. **[CA] `ExampleOfUseThreadStdLib_ThreadLifecycleContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
61. **[CA] `ExampleOfUseThreadStdLib_ThreadSyncContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)
62. **[CA] `ExampleOfUseThreadStdLib_ThreadSystemContract.flux`** (`ext_1.0`, `ext_2.0`, `ext_3.0`): `HOST_ABI_UNSUPPORTED` — Import proprietário "flux_host"."call" fora do perfil WASI standalone (`wasmer`/`node`)

## 📊 Relatório de Regressão vs Baseline Fixa

- **Baseline de referência (fixa):** `examples/00_Standarts/compliance_WASMER_CA00.md`
- **Relatório atual:** `examples/00_Standarts/compliance_WASMER_CA01.md`

| Métrica | Baseline 00 | Atual 01 | Delta |
| :--- | ---: | ---: | ---: |
| `in` | 380/380 | 396/396 (1 🟦) | +16 |
| `int/ext 1.0` | 338/380 | 396/396 (12 🟦) | +58 (falhas: -42) |
| `int/ext 2.0` | 338/380 | 396/396 (12 🟦) | +58 (falhas: -42) |
| `int/ext 3.0` | 338/380 | 396/396 (12 🟦) | +58 (falhas: -42) |
| `wabt 1.0/2.0` | 380/380 | 396/396 (12 🟦) | +16 |
| `wtools 3.0` | 380/380 | 396/396 (12 🟦) | +16 |
| `result` | 338/380 | 396/396 (1 🟦) | +58 (falhas: -42) |

### ❌ Regressões Detectadas (✅/🟦 → ❌): 0

Nenhuma regressão detectada em relação à baseline `examples/00_Standarts/compliance_WASMER_CA00.md`.

### ✅ Melhorias Detectadas (❌ → ✅): 42

- **[CA] `ExampleOfFvmClient.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfHardwareDetection.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseArchiveStdLib_ArchiveManagementContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseDbStdLib_DbColumnContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseDbStdLib_DbDocContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseDbStdLib_DbGraphContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseDbStdLib_DbKvContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseDbStdLib_DbSqlContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseDbStdLib_DbValidationContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseDbStdLib_DbVectorContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseDbStdLib_WithIoInspection.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseFileSignatureStdLib_FileAuthSignatureContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseFileSignatureStdLib_FileDirectorySignatureContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseFileSignatureStdLib_FileFormatSignatureContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseFileSignatureStdLib_FileHashSignatureContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseGfxStdLib_GfxPrimitivesContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseGraphPlotStdLib_CurvilinearCoords.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseGraphPlotStdLib_Distribution.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseGraphPlotStdLib_EngineeringControl.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseGraphPlotStdLib_InteractiveDemo.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseGraphPlotStdLib_SurfaceAndFields.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseGuiStdLib_CanvasButtons.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseGuiStdLib_GuiWidgetButtonContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseIoStdLib_IoArchiveContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseIoStdLib_IoBinaryFileContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseIoStdLib_IoDirectoryContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseIoStdLib_IoFileContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseIoStdLib_IoFileInspectionContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseIoStdLib_IoFileLineContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseNativeGfxStdLib_CanvasButtons.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseNativeGfxStdLib_InteractiveDemo.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseNetStdLib_NetHttpContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseNetStdLib_NetIpContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseNetStdLib_NetSocketContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseOsStdLib_OsEnvContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseOsStdLib_OsInfoContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseOsStdLib_OsProcessContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseOsStdLib_OsSystemContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseThreadStdLib_ThreadChannelContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseThreadStdLib_ThreadLifecycleContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseThreadStdLib_ThreadSyncContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`
- **[CA] `ExampleOfUseThreadStdLib_ThreadSystemContract.flux`**: melhorou em `int/ext 1.0, int/ext 2.0, int/ext 3.0, result`

### 📂 Diferenças de Conjunto de Arquivos vs Baseline

- **Adicionados (16):** `CA:ExampleOfError_SEM017_UnsafeRequired.flux`, `CA:ExampleOfLowLevelFfiAndStructs.flux`, `CA:ExampleOfPolyglotAsm.flux`, `CA:ExampleOfPolyglotCuda.flux`, `CA:ExampleOfPolyglotExternalFile.flux`, `CA:ExampleOfPolyglotFortran.flux`, `CA:ExampleOfPolyglotGo.flux`, `CA:ExampleOfPolyglotIntegration.flux`, `CA:ExampleOfPolyglotNasm.flux`, `CA:ExampleOfPolyglotPascal.flux`, `CA:ExampleOfPolyglotPython.flux`, `CA:ExampleOfUseLowLevelStdLib_LowLevelAtomicsContract.flux`, `CA:ExampleOfUseLowLevelStdLib_LowLevelCpuIntrinsicContract.flux`, `CA:ExampleOfUseLowLevelStdLib_LowLevelPolyglotContract.flux`, `CA:ExampleOfUseLowLevelStdLib_LowLevelRawMemContract.flux`, `CA:ExampleOfUseLowLevelStdLib_LowLevelTlsContract.flux`

## 🔍 Detalhamento de Erros e Evidências (0 ocorrência(s))

Nenhuma divergência detectada entre executores internos e externos.
