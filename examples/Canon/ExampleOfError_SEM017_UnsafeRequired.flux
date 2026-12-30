#L EXPECT_ERROR: SEM017
#L Exemplo de Erro Semantico: chamada LowLevel/rawptr fora de bloco unsafe
use LowLevelStdLib as Low

program (ExampleOfError_SEM017_UnsafeRequired) {
      mut as rawptr: ptr = lowRawAlloc(16)
      println("null=" + lowRawIsNull(ptr))
}
