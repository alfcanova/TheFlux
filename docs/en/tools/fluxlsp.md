# 🛠️ `fluxlsp` — fluxlsp — Language Server Protocol (LSP) Server & UDL Exporter

> **Canonical Binary**: `bin/fluxlsp.exe (Windows) / bin/fluxlsp (Linux)`  
> **Source Code**: [`src/tools/fluxlsp/fluxlsp.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxlsp/fluxlsp.flux)  
> **Official Version**: `v1.2.0`  
> **Status**: ✅ Certified across TheFlux v1.2.0 ecosystem

---

## 1. Overview and Capabilities

**`fluxlsp`** is the official TheFlux Language Server Protocol (LSP) implementation over JSON-RPC 2.0 (`stdio`) and Notepad++ UDL 2.1 syntax exporter (`--xml`).

It delivers real-time diagnostics (including canonical **3-space indentation validation `LSP_INDENT`** and tab checks `LSP_NO_TAB`), hover documentation, snippet completion, go-to-definition, document formatting, and document symbol outlines.

---

## 2. Operational Modes & Architecture

### 2.1 LSP Server (`stdio` JSON-RPC 2.0)
Advertised `initialize` capabilities (`serverInfo.version: "1.2.0"`):
- `textDocumentSync: 1`, `hoverProvider`, `completionProvider` (triggers `.`, `:`, `#`), `definitionProvider`, `documentFormattingProvider`, `documentSymbolProvider`.
- Live `textDocument/publishDiagnostics` with canonical **3-space** indentation checking.

### 2.2 Notepad++ UDL 2.1 XML Generator (`--xml [path]`)
Exports Notepad++ XML syntax definition (defaults to `theflux_npp.xml`).

---

## 3. Input Specification and Command-Line Options

| Option / Flag | Argument | Default | Description |
|---|---|---|---|
| *none* | — | — | Starts JSON-RPC 2.0 LSP server on `stdio` |
| `--xml` | `[path]` | `theflux_npp.xml` | Exports Notepad++ UDL 2.1 XML definition |
| `-h`, `--help` | *none* | — | Displays CLI help |
| `-v`, `--version` | *none* | — | Prints version (`fluxlsp version 1.2.0`) |

---

## 4. Return and Output Specifications

### 4.1 Exit Codes
| Exit Code | Meaning | Condition |
|:---:|---|---|
| `0` | **Success** | Clean LSP shutdown or XML export succeeded |
| `1` | **I/O or Protocol Error** | XML write error or broken JSON-RPC stream |

---

## 5. Canonical Usage Examples

```powershell
fluxlsp
fluxlsp --xml theflux_notepadpp.xml
```
