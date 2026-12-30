# 🔌 Conector FDSL e Interface de Agente `FvmClient`

> **Código-Fonte do Agente**: [`src/tools/fluxvm/FvmClient.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FvmClient.fdsl)  
> **Contrato Canônico**: [`src/tools/fluxvm/FvmContract.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FvmContract.fdsl)  
> **Versão Oficial**: `v1.2.0`  
> **Status**: ✅ Conector Oficial Cross-Platform (Windows Named Pipe / POSIX Unix Socket)

---

## 1. Visão Geral

O módulo [`src/tools/fluxvm/`](file:///D:/Projetos/TheFlux/src/tools/fluxvm) expõe o cliente programático em TheFlux para acionar o binário nativo [`fluxvm`](fluxvm.md), resolver sua localização cross-platform e despachar bytecodes binários **`FLXB v2`** localmente ou via IPC residente.

---

## 2. Especificação do Contrato `FvmContract`

```flux
contract (FvmContract) {
      #L Resolve caminho cross-platform do executavel fluxvm
      op fvmResolveBin () as string

      #L Injeta bytecode .fvmbc (FLXB v2 hex) no servico residente via IPC
      op fvmInjectBytecode (as string: bytecode_hex, as string: stdin_text) as map

      #L Executa arquivo de bytecode .fvmbc (auto-detecta servico ativo ou fallback local)
      op fvmExecuteFile (as string: fvmbc_path, as string: stdin_text) as map

      #L Checa se o servico residente fluxvm esta ativo e respondendo
      op fvmIsServiceActive () as bool
}
```

### Operações Disponíveis
- **`fvmResolveBin () as string`**: localiza `.\bin\fluxvm.exe` / `./bin/fluxvm` ou `$FLUX_HOME/bin/fluxvm*` conforme a plataforma (`stdOsPlatform()`).
- **`fvmIsServiceActive () as bool`**: invoca `fluxvm --ping` e retorna `true` quando o daemon/serviço ativo responde com código `0`.
- **`fvmExecuteFile (fvmbc_path, stdin_text) as map`**: executa arquivo `.fvmbc` passando opcionalmente `--stdin`, retornando `{ "success": true, "stdout": ... }`.
- **`fvmInjectBytecode (bytecode_hex, stdin_text) as map`**: grava temporariamente o payload hexadecimal `FLXB v2` via `stdIoWriteHexFile`, executa `fluxvm --inject` e remove o arquivo temporário.

---

## 3. Exemplo de Uso Canônico

```flux
use RuntimeStdLib
use FvmClient

program (ExampleOfFvmClient) {
      mut as bool: active = FvmClient::fvmIsServiceActive()
      println("FVM Service ativo? " + active)
      mut as string: bin_path = FvmClient::fvmResolveBin()
      println("Binario FVM: " + bin_path)
}
```
