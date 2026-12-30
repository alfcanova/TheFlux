# 🛠️ `fluxlsp` — fluxlsp — Servidor Language Server Protocol (LSP) e Exportador UDL

> **Binário Canônico**: `bin/fluxlsp.exe (Windows) / bin/fluxlsp (Linux)`  
> **Código-Fonte**: [`src/tools/fluxlsp/fluxlsp.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxlsp/fluxlsp.flux)  
> **Versão Oficial**: `v1.2.0`  
> **Status**: ✅ Homologado no ecossistema TheFlux v1.2.0

---

## 1. Visão Geral e Funcionalidades

O **`fluxlsp`** é o servidor de linguagem oficial da linguagem TheFlux (LSP JSON-RPC 2.0 via `stdio`) e gerador de realce sintático UDL 2.1 (`--xml`) para Notepad++.

Ele integra diagnósticos em tempo real (incluindo checagem canônica **`LSP_INDENT` em múltiplos de 3 espaços** e detecção de tabs `LSP_NO_TAB`), hover docs, autocompletar com snippets, navegação para definição, formatação (`textDocument/formatting`) e símbolos de contorno (`textDocument/documentSymbol`).

---

## 2. Modos de Operação e Arquitetura

### 2.1 Servidor LSP (`stdio` JSON-RPC 2.0)
Capacidades anunciadas em `initialize` (`serverInfo.version: "1.2.0"`):
- `textDocumentSync: 1`, `hoverProvider`, `completionProvider` (gatilhos `.`, `:`, `#`), `definitionProvider`, `documentFormattingProvider`, `documentSymbolProvider`.
- Emissão de `textDocument/publishDiagnostics` com regras canônicas de **3 espaços**.

### 2.2 Gerador XML UDL 2.1 (`--xml [caminho]`)
Exporta definição XML de palavras-chave, operadores e comentários para Notepad++ (padrão `theflux_npp.xml`).

---

## 3. Especificação de Entradas e Opções de Linha de Comando

| Opção / Flag | Argumento | Padrão | Descrição |
|---|---|---|---|
| *nenhuma* | — | — | Inicia servidor LSP JSON-RPC 2.0 em `stdio` |
| `--xml` | `[caminho]` | `theflux_npp.xml` | Exporta arquivo XML UDL 2.1 para Notepad++ |
| `-h`, `--help` | *nenhum* | — | Exibe manual de ajuda |
| `-v`, `--version` | *nenhum* | — | Exibe versão (`fluxlsp version 1.2.0`) |

---

## 4. Especificação de Retornos e Saídas

### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Sucesso** | Encerramento limpo do LSP (`shutdown`/`exit`) ou XML gravado |
| `1` | **Erro de I/O ou Protocolo** | Erro ao gravar XML ou quebra de pipe JSON-RPC |

---

## 5. Exemplos Canônicos de Uso

```powershell
fluxlsp
fluxlsp --xml theflux_notepadpp.xml
```
