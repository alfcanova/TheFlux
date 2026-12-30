# 🔌 FDSL Connector and Agent Interface `FvmClient`

> **Agent Implementation**: [`src/tools/fluxvm/FvmClient.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FvmClient.fdsl)  
> **Canonical Contract**: [`src/tools/fluxvm/FvmContract.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxvm/FvmContract.fdsl)  
> **Official Version**: `v1.2.0`  
> **Status**: ✅ Official Cross-Platform FDSL Client (Windows Named Pipe / POSIX Unix Socket)

---

## 1. Overview

The [`src/tools/fluxvm/`](file:///D:/Projetos/TheFlux/src/tools/fluxvm) package exposes TheFlux's programmatic agent interface for locating the native [`fluxvm`](fluxvm.md) binary and dispatching **`FLXB v2`** binary bytecodes locally or via resident IPC.

---

## 2. `FvmContract` Specification

```flux
contract (FvmContract) {
      #L Resolve cross-platform path to fluxvm binary
      op fvmResolveBin () as string

      #L Inject .fvmbc (FLXB v2 hex) bytecode into active resident service via IPC
      op fvmInjectBytecode (as string: bytecode_hex, as string: stdin_text) as map

      #L Execute .fvmbc bytecode file (auto-detects active service or local fallback)
      op fvmExecuteFile (as string: fvmbc_path, as string: stdin_text) as map

      #L Check whether resident fluxvm service is active and responsive
      op fvmIsServiceActive () as bool
}
```

### Exported Operations
- **`fvmResolveBin () as string`**: resolves `.\bin\fluxvm.exe` / `./bin/fluxvm` or `$FLUX_HOME/bin/fluxvm*` via `stdOsPlatform()`.
- **`fvmIsServiceActive () as bool`**: executes `fluxvm --ping` returning `true` when the resident daemon responds with exit code `0`.
- **`fvmExecuteFile (fvmbc_path, stdin_text) as map`**: executes a `.fvmbc` file with optional `--stdin`, returning `{ "success": true, "stdout": ... }`.
- **`fvmInjectBytecode (bytecode_hex, stdin_text) as map`**: materializes `FLXB v2` hex payload via `stdIoWriteHexFile`, dispatches `fluxvm --inject`, and cleans up temporary files.

---

## 3. Canonical Usage Example

```flux
use RuntimeStdLib
use FvmClient

program (ExampleOfFvmClient) {
      mut as bool: active = FvmClient::fvmIsServiceActive()
      println("FVM Service active? " + active)
      mut as string: bin_path = FvmClient::fvmResolveBin()
      println("FVM Binary: " + bin_path)
}
```
