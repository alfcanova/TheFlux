# 📊 Tabela Unificada de Conformidade Interna TheFlux (`compliance_all.py`)

> **Status**: Concluído (379/379 arquivos) | **Atualizado em**: `2026-12-26 18:40:44` (início `2026-12-26 18:08:10`)
> **Suítes**: `examples/Canon/`
> **Compilador**: `D:\Projetos\TheFlux\bin\fluxc.exe` | **Toolchain Wasm Interna**: `D:\Projetos\TheFlux\bin\fluxwas.exe`
> **Colunas**: `in` (referência AST) | `vm+vmr` (1º bytecode `.fvmbc`, 2º execução VM) | `llvm` (nativo `.exe`) | `wat/was 1.0`, `2.0`, `3.0` (1º `flux->wat` + `fluxwas wat2was` == `flux->was` direto; 2º execução `fluxwas run` == `in`) | `result` (`✅` se 10/10 verdes)

## 📦 Suíte CA: Canon (Linguagem & Standard Library) (379/379)

### Programas Regulares de Execução

#### Tabela de conformidade — página 1

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfAccessors.flux                                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfAgent.flux                                                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfArithmetic.flux                                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfAs.flux                                                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfAssignmentArithmetic.flux                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfAssignmentBitwise.flux                                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfAsync.flux                                                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfAwait.flux                                                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfBitwise.flux                                               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfBool.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 2

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfBorrow.flux                                                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfBreak.flux                                                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfBuscaAStar.flux                                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfBuscaBinaria.flux                                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfBuscaDijkstra.flux                                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfBuscaEmLargura.flux                                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfBuscaEmProfundidade.flux                                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfBuscaSequencial.flux                                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfCalculadoraExecutar.flux                                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfChar.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 3

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfComments.flux                                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfComparison.flux                                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfComplexType.flux                                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfComptime.flux                                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfContinue.flux                                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfContract.flux                                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfData.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfDataflow.flux                                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfDatetime.flux                                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfEmit.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 4

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfEnsure.flux                                                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfEnum.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfFail.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfFibonacci.flux                                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfFloat.flux                                                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfFloatType.flux                                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfFunction.flux                                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfFunctionReturn.flux                                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfFvmClient.flux                                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfImpl.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 5

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfImut.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfIn.flux                                                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfInfinite.flux                                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfInfiniteFor.flux                                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfInfiniteWhile.flux                                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfInput.flux                                                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfInteger.flux                                               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfIntType.flux                                               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfKeep.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfLineContinuationDelimiters.flux                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 6

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfLineContinuationOperators.flux                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfList.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfLogical.flux                                               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfMap.flux                                                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfMatch.flux                                                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfMeta.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfMove.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfMut.flux                                                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfNice.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfNone.flux                                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 7

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfOf.flux                                                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfOp.flux                                                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfPrint.flux                                                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfProgram.flux                                               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfRangeSlice.flux                                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfRoute.flux                                                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfRouteDefault.flux                                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfRouteIf.flux                                               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfRouteLogical.flux                                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfRouteMembership.flux                                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 8

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfRouteNumeric.flux                                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfRouteSubjects.flux                                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfScalar.flux                                                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSet.flux                                                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfShortCircuit.flux                                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSlices.flux                                                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortBitonic.flux                                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortBogo.flux                                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortBubble.flux                                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortComb.flux                                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 9

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfSortGnome.flux                                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortHeap.flux                                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortInsertion.flux                                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortMerge.flux                                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortMergeBottomUp.flux                                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortMergeTopDown.flux                                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortOddEven.flux                                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortPancake.flux                                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortQuick.flux                                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortRadix.flux                                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 10

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfSortSelection.flux                                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortShaker.flux                                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortShell.flux                                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSortStooge.flux                                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSpawn.flux                                                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSpecialTypes.flux                                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSplitJoin.flux                                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfSpy.flux                                                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfString.flux                                                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfStringInterpolation.flux                                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 11

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfStringType.flux                                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfStruct.flux                                                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfStructuredErrors.flux                                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfTensor.flux                                                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUnderscore.flux                                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUnsafe.flux                                                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUse.flux                                                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseArchiveStdLib_ArchiveManagementContract.flux            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCharStdLib_CharAsciiContract.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCharStdLib_CharClassificationContract.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 12

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseCharStdLib_CharCompareContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCharStdLib_CharHexContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCharStdLib_CharTransformContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCharStdLib_CharUtilityContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressBzip2Contract.flux               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressDeflateContract.flux             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressGzipContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressInspectionContract.flux          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressLzmaContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressXzContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 13

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseCompressStdLib_CompressZlibContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseCompressStdLib_CompressZstdContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertBaseContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertComplexContract.flux               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertEncodingContract.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertNumericContract.flux               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertParsingContract.flux               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseConvertStdLib_ConvertStringContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeCompareContract.flux             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeDateContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 14

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseDateTimeStdLib_DateTimeFormatContract.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeMonotonicContract.flux           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeTimeContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDateTimeStdLib_DateTimeTimeZoneContract.flux            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDbStdLib_DbColumnContract.flux                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDbStdLib_DbDocContract.flux                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDbStdLib_DbGraphContract.flux                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDbStdLib_DbKvContract.flux                              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDbStdLib_DbSqlContract.flux                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDbStdLib_DbValidationContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 15

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseDbStdLib_DbVectorContract.flux                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDbStdLib_WithIoInspection.flux                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugAssertContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugDiffContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugFilterContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugInspectContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugLoggingContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugPipelineContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugProfileContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDebugStdLib_DebugStateContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 16

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseDslStdLib_DslAsmContract.flux                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDslStdLib_DslAstContract.flux                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDslStdLib_DslExecutionContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDslStdLib_DslLexerContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDslStdLib_DslParserContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDslStdLib_DslSandboxContract.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDslStdLib_LogoDsl.flux                                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseDslStdLib_UserDslFolder.flux                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFileSignatureStdLib_FileAuthSignatureContract.flux      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFileSignatureStdLib_FileDirectorySignatureContract.flux |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 17

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseFileSignatureStdLib_FileFormatSignatureContract.flux    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFileSignatureStdLib_FileHashSignatureContract.flux      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFinStdLib_FinAmortizationContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFinStdLib_FinComparisonContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFinStdLib_FinDecimalContract.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFinStdLib_FinDepreciationContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFinStdLib_FinFormatContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFinStdLib_FinRateContract.flux                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFinStdLib_FinTimeValueOfMoneyContract.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFormatStdLib_FormatCsvContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 18

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseFormatStdLib_FormatEncodingContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFormatStdLib_FormatJsonContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFormatStdLib_FormatTomlContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFormatStdLib_FormatYamlContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFsmStdLib_FsmAuditContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFsmStdLib_FsmDefinitionContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFsmStdLib_FsmExecutionContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFsmStdLib_FsmExportContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseFsmStdLib_FsmQueryContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxCameraContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 19

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseGfxStdLib_GfxCollisionContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxColorContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxConstantsContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxInputContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxOpticsPhysicsContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxPrimitivesContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxStateContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGfxStdLib_GfxTextureContract.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGraphPlotStdLib_CurvilinearCoords.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGraphPlotStdLib_Distribution.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 20

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseGraphPlotStdLib_EngineeringControl.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGraphPlotStdLib_InteractiveDemo.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGraphPlotStdLib_SurfaceAndFields.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGuiStdLib_CanvasButtons.flux                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiConstantsContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiLayoutContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiScrollAreaContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiStateContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiThemeContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiWidgetBasicContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 21

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseGuiStdLib_GuiWidgetButtonContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiWidgetInputContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseGuiStdLib_GuiWidgetSliderContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseHashStdLib_HashChecksumContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseHashStdLib_HashCryptoContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseHashStdLib_HashDistributedContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseHashStdLib_HashIntegerContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseHashStdLib_HashSecurityContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseIoStdLib_IoArchiveContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseIoStdLib_IoBinaryFileContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 22

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseIoStdLib_IoDirectoryContract.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseIoStdLib_IoFileContract.flux                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseIoStdLib_IoFileInspectionContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseIoStdLib_IoFileLineContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseIoStdLib_IoInputContract.flux                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseIoStdLib_IoPathContract.flux                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseIoStdLib_IoPrintContract.flux                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixAdvancedDecompositionContract.flux   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixDecompositionContract.flux           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixEigenContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 23

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseLinAlgStdLib_MatrixEigenvectors.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixFactoryContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixQRContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_MatrixSVDContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_Tensor3x3x3.flux                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorArithmeticContract.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorCoreContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorEinsumContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorElementwiseContract.flux             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorMathContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 24

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseLinAlgStdLib_TensorMultilinearContract.flux             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorReductionContract.flux               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorStridesContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_TensorTransformContract.flux               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLinAlgStdLib_VectorGeometryContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseListStdLib_ListAccessContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseListStdLib_ListAggregateContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseListStdLib_ListBasicContract.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseListStdLib_ListCombinatorContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseListStdLib_ListMutationContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 25

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseListStdLib_ListSearchContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseListStdLib_ListSelectionContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseListStdLib_ListTransformContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseListStdLib_ListUtilityContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelAlignmentContract.flux           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelBitInspectionContract.flux       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelBitwiseContract.flux             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelBlockMemoryContract.flux         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelBufferContract.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelConstantsContract.flux           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 26

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseLowLevelStdLib_LowLevelEndiannessContract.flux          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelMemoryAccessContract.flux        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseLowLevelStdLib_LowLevelShiftRotateContract.flux         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMapStdLib_MapAccessContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMapStdLib_MapAggregateContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMapStdLib_MapBasicContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMapStdLib_MapEntryContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMapStdLib_MapMutationContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMapStdLib_MapRelationContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMapStdLib_MapSearchContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 27

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseMapStdLib_MapSelectionContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMapStdLib_MapTransformContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMapStdLib_MapUtilityContract.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMathStdLib_AngleConversionContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMathStdLib_BasicArithmeticContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMathStdLib_CombinatoricsContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMathStdLib_ExponentialLogContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMathStdLib_FloatElementaryContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMathStdLib_HyperbolicContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMathStdLib_MathConstantsContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 28

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseMathStdLib_RootsAndRoundingContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMathStdLib_SpecialFunctionsContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseMathStdLib_TrigonometryContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseNativeGfxStdLib_CanvasButtons.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseNativeGfxStdLib_InteractiveDemo.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseNetStdLib_NetHttpContract.flux                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseNetStdLib_NetIpContract.flux                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseNetStdLib_NetSocketContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseNetStdLib_NetUrlContract.flux                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOoStdlib_EncapsulamentoImutabilidadeCampos.flux         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 29

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseOoStdlib_EncapsulamentoModuloAgente.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOoStdlib_HerancaComportamentoContratos.flux             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOoStdlib_HerancaDadosComposicao.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOoStdLib_OoCastingContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOoStdLib_OoDispatchContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOoStdLib_OoIntrospectionContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOoStdLib_OoLifecycleContract.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOoStdLib_OoValidationContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOoStdlib_PolimorfismoDinamico.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOoStdlib_PolimorfismoEstaticoCompilacao.flux            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 30

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseOsStdLib_OsEnvContract.flux                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOsStdLib_OsInfoContract.flux                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOsStdLib_OsProcessContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseOsStdLib_OsSystemContract.flux                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysAstrophysicsContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysConstantsContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysDynamicsContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysElectromagnetismContract.flux            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysEnergyContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysKinematicsContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 31

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUsePhysStdLib_PhysQuantumRelativityContract.flux           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysRigidBody2DContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUsePhysStdLib_PhysThermodynamicsAndWavesContract.flux      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRandomStdLib_RandomDistributionContract.flux            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRandomStdLib_RandomGeneratorContract.flux               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRandomStdLib_RandomSequenceContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRandomStdLib_RandomUtilityContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexCaptureContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexPresetContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexSearchContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 32

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseRegexStdLib_RegexTransformContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRegexStdLib_RegexUtilityContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRuntimeStdLib_RuntimeControlContract.flux               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRuntimeStdLib_RuntimeHostContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRuntimeStdLib_RuntimeMemoryContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseRuntimeStdLib_RuntimeTypeContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSetStdLib_SetAccessContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSetStdLib_SetAggregateContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSetStdLib_SetAlgebraContract.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSetStdLib_SetBasicContract.flux                         |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 33

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseSetStdLib_SetMutationContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSetStdLib_SetRelationContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSetStdLib_SetSearchContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSetStdLib_SetSelectionContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSetStdLib_SetTransformContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSetStdLib_SetUtilityContract.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSimdStdLib_SimdMaskContract.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSimdStdLib_SimdMatrixContract.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSimdStdLib_SimdVectorArithmeticContract.flux            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSimdStdLib_SimdVectorReductionContract.flux             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 34

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseStatStdLib_StatCentralTendencyContract.flux             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStatStdLib_StatCorrelationContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStatStdLib_StatDispersionContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStatStdLib_StatDistributionContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStatStdLib_StatInferenceContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStatStdLib_StatOrderAndQuantilesContract.flux           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStatStdLib_StatShapeContract.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStatStdLib_StatSummaryContract.flux                     |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStringStdLib_StringAccessContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStringStdLib_StringBasicContract.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 35

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseStringStdLib_StringMutationContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStringStdLib_StringSearchContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStringStdLib_StringSelectionContract.flux               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStringStdLib_StringTransformContract.flux               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStringStdLib_StringUtilityContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStringStdLib_StringValidationContract.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStructStdLib_StructConversionContract.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStructStdLib_StructCoreContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStructStdLib_StructIntrospectionContract.flux           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseStructStdLib_StructMemoryContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 36

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseSymbolicStdLib_SymbolicCalculusContract.flux            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicCoreContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicFormatContract.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicMatrixContract.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicPolyContract.flux                |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicSolverContract.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicSubstitutionContract.flux        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicTransformContract.flux           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseSymbolicStdLib_SymbolicValidationContract.flux          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseThreadStdLib_ThreadChannelContract.flux                 |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

#### Tabela de conformidade — página 37

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfUseThreadStdLib_ThreadLifecycleContract.flux               |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseThreadStdLib_ThreadSyncContract.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfUseThreadStdLib_ThreadSystemContract.flux                  |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

### 🧪 Tabela de Conformidade — Testes de Diagnósticos e Erros (Negativos)

| arquivo                                                             |   in    | vm+vmr  |  llvm   | wat/was 1.0  | wat/was 2.0 | wat/was 3.0  | result  |
| ------------------------------------------------------------------- | ------- | ------- | ------- | ------------ | ----------- | ------------ | ------- |
| ExampleOfError_IMP201_ModuleNotFound.flux                           |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_LEX001_InvalidHashComment.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_OWN501_CannotMutateImmutable.flux                    |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_OWN505_CollectionCannotBeImmutable.flux              |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_RT701_DivisionByZero.flux                            |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_RT706_MathLogDomain.flux                             |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_RT707_MathSqrtNegative.flux                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_SEM303_UndefinedIdentifier.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_SYN100_UnexpectedToken.flux                          |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_SYN150_TensorRequiresShape.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_SYN160_ListRequiresOfType.flux                       |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_SYN161_SetRequiresOfType.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_TYP401_ExpectIntGotFloat.flux                        |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_TYP402_ExpectIntGotComplex.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_TYP411_ExpectComplexGotInt.flux                      |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |
| ExampleOfError_TYP413_ExpectComplexGotString.flux                   |   ✅    |  ✅✅  |   ✅    |    ✅✅     |    ✅✅     |    ✅✅     |   ✅    |

## 📈 Relatório Sintético Consolidado

#### Resumo por Coluna da Tabela

| Coluna | Aprovados | Total | Taxa | Status |
| :--- | ---: | ---: | ---: | :---: |
| `in` | 379 | 379 | 100.00% | ✅ |
| `vm+vmr` | 379 | 379 | 100.00% | ✅ |
| `llvm` | 379 | 379 | 100.00% | ✅ |
| `wat/was 1.0` | 379 | 379 | 100.00% | ✅ |
| `wat/was 2.0` | 379 | 379 | 100.00% | ✅ |
| `wat/was 3.0` | 379 | 379 | 100.00% | ✅ |
| `result` | 379 | 379 | 100.00% | ✅ |

#### Distribuição das Colunas Duplas (`✅✅` / `✅❌` / `❌✅` / `❌❌`)

| Coluna Dupla | `✅✅` | `✅❌` | `❌✅` | `❌❌` |
| :--- | ---: | ---: | ---: | ---: |
| `vm+vmr` | 379 | 0 | 0 | 0 |
| `wat/was 1.0` | 379 | 0 | 0 | 0 |
| `wat/was 2.0` | 379 | 0 | 0 | 0 |
| `wat/was 3.0` | 379 | 0 | 0 | 0 |

#### Quebra Granular por Sub-Check (10 verificações por arquivo)

- **IN (referência AST)**: ✅ `379/379` (100.00%)
- **VM (compilação bytecode .fvmbc)**: ✅ `379/379` (100.00%)
- **VMR (execução VM vs in)**: ✅ `379/379` (100.00%)
- **LLVM (compilação + execução nativa vs in)**: ✅ `379/379` (100.00%)
- **WAT/WAS 1.0 [1º ícone: wat + wat2was == was]**: ✅ `379/379` (100.00%)
- **WAT/WAS 1.0 [2º ícone: execução VM 1.0 vs in]**: ✅ `379/379` (100.00%)
- **WAT/WAS 2.0 [1º ícone: wat + wat2was == was]**: ✅ `379/379` (100.00%)
- **WAT/WAS 2.0 [2º ícone: execução VM 2.0 vs in]**: ✅ `379/379` (100.00%)
- **WAT/WAS 3.0 [1º ícone: wat + wat2was == was]**: ✅ `379/379` (100.00%)
- **WAT/WAS 3.0 [2º ícone: execução VM 3.0 vs in]**: ✅ `379/379` (100.00%)
- **TOTAL DE SUB-CHECKS**: ✅ `3790/3790` (100.00%)

## 📊 Relatório de Regressão vs Baseline Fixa

- **Baseline de referência (fixa):** `examples/00_Standarts/compliance_ALL_CA00.md`
- **Relatório atual:** `examples/00_Standarts/compliance_ALL_CA01.md`

| Métrica | Baseline 00 | Atual 01 | Delta |
| :--- | ---: | ---: | ---: |
| `in` | 377/377 | 379/379 | +2 |
| `vm+vmr` | 377/377 | 379/379 | +2 |
| `llvm` | 377/377 | 379/379 | +2 |
| `wat/was 1.0` | 377/377 | 379/379 | +2 |
| `wat/was 2.0` | 377/377 | 379/379 | +2 |
| `wat/was 3.0` | 377/377 | 379/379 | +2 |
| `result` | 377/377 | 379/379 | +2 |

### ❌ Regressões Detectadas (✅ → ❌): 0

Nenhuma regressão detectada em relação à baseline `examples/00_Standarts/compliance_ALL_CA00.md`.

### ✅ Melhorias Detectadas (❌ → ✅): 0

Nenhuma melhoria pontual em relação à baseline.

### 📂 Diferenças de Conjunto de Arquivos vs Baseline

- **Adicionados (2):** `CA:ExampleOfLineContinuationDelimiters.flux`, `CA:ExampleOfLineContinuationOperators.flux`

## 🔍 Detalhamento de Erros e Evidências (0 ocorrência(s))

Nenhuma falha ou divergência detectada em nenhum dos 10 sub-checks.
