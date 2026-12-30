# 🧪 `fluxwast` — fluxwast — Executor Oficial Interno de Suítes W3C WebAssembly (.wast)

> **Binário Canônico**: `bin/fluxwast.exe (Windows) / bin/fluxwast (Linux)`  
> **Código-Fonte**: [`src/tools/fluxwast/FluxWastTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/FluxWastTool.fdsl)  
> **Versão Oficial**: `v1.2.0`  
> **Status**: ✅ Homologado no ecossistema TheFlux v1.2.0

---

## 1. Visão Geral e Funcionalidades

O **`fluxwast`** é o executor oficial e **100% interno** de scripts de teste normativos W3C **`.wast`** para **WebAssembly 1.0, 2.0 e 3.0** ([`fluxwast.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/fluxwast.flux), [`FluxWastTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/FluxWastTool.fdsl) e [`FluxWastEngine.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwast/FluxWastEngine.fdsl)).

Sem utilizar nenhum executor ou montador externo, ele processa todas as diretivas oficiais W3C (`(module)`, `(module binary ...)`, `(module quote ...)`, `register`, `spectest`, `invoke`, `get`, `assert_return`, `assert_trap`, `assert_exception`, `assert_exhaustion`, `assert_malformed`, `assert_invalid`, `assert_unlinkable`) e executa roundtrip normativo `was2wat → wat2was` nos módulos positivos.

---

## 2. Modos de Operação e Arquitetura

### 2.1 Detecção Automática de Versão (`auto`) & Modos de Saída
- **Auto-detecção**: infere `3.0` (`assert_exception`, `tag`, `try_table`, `rec`, `struct.`, `array.`, `i31.`, `return_call`), `2.0` (`v128`, `externref`, `ref.null`, `memory.copy`, `table.get`, `trunc_sat`) ou `1.0` conforme caminho/conteúdo do `.wast`.
- **Modo Humano (Padrão)**: imprime `[PASS]`/`[FAIL]` com contadores por categoria (`mod`, `rt`, `mal`, `inv`, `lnk`, `exec`, `asserts`).
- **Modo Máquina (`--machine`)**: emite registros estruturados `FLUXWAST_STAT|...` e `FLUXWAST_ERR|<cat>|<linha>|<msg>` consumidos por [`examples/00_compliance_wast.py`](file:///D:/Projetos/TheFlux/examples/00_compliance_wast.py).

---

## 3. Especificação de Entradas e Opções de Linha de Comando

| Flag | Argumento | Padrão | Descrição |
|---|---|---|---|
| `-s`, `--std`, `--was-version` | `<1.0\|2.0\|3.0\|auto>` | `auto` | Versão W3C WebAssembly usada na validação/execução |
| `--no-roundtrip` | *nenhum* | `false` | Pula a checagem `was2wat → wat2was` nos módulos positivos |
| `--max-errors` | `<N>` | `50` | Limite de erros detalhados exibidos (`0` = ilimitado) |
| `--machine` | *nenhum* | `false` | Emite protocolo estruturado `FLUXWAST_STAT` / `FLUXWAST_ERR` |
| `--probe-exhaustion` | *nenhum* | `false` | Modo de sonda isolada para diretiva `assert_exhaustion` |
| `--directive-idx` | `<idx>` | `0` | Índice específico da diretiva alvo na sonda isolada |
| `-v`, `--version` | *nenhum* | — | Exibe `fluxwast version 1.2.0` |
| `-h`, `--help` | *nenhum* | — | Exibe ajuda completa |

---

## 4. Especificação de Retornos e Saídas

### 4.1 Códigos de Término e Protocolo
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **100% Aprovado** | Todas as diretivas (`mod`, `rt`, `mal`, `inv`, `lnk`, `exec`) aprovadas |
| `1` | **Falha** | Arquivo inválido ou divergência em alguma asserção normativa |

---

## 5. Exemplos Canônicos de Uso

```powershell
fluxwast -s 1.0 vendor\wa-1.0\test\core\address.wast
fluxwast -s 2.0 vendor\wa-2.0\test\core\simd_lane.wast
fluxwast -s 3.0 --machine vendor\wa-3.0\test\core\gc\struct.wast
```
