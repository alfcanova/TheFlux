# 🛠️ `fluxlinter` — fluxlinter — Utilitário de Análise Estática e Linter Canônico

> **Binário Canônico**: `bin/fluxlinter.exe (Windows) / bin/fluxlinter (Linux)`  
> **Código-Fonte**: [`src/tools/fluxlinter/fluxlinter.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxlinter/fluxlinter.flux)  
> **Versão Oficial**: `v1.2.0`  
> **Status**: ✅ Homologado no ecossistema TheFlux v1.2.0

---

## 1. Visão Geral e Funcionalidades

O **`fluxlinter`** é o analisador estático e linter canônico do TheFlux. Inspirado no Clippy (`rustc`), realiza inspeções estruturais e semânticas sobre AST e tokens para identificar bugs lógicos, padrões suspeitos, desvios de estilo e complexidade desnecessária, oferecendo correção automática (`--fix`).

---

## 2. Modos de Operação e Arquitetura

### 2.1 Categorias e 11 Regras Registradas
| Categoria | Nível Padrão | Regras |
|---|:---:|---|
| **`correctness`** | `deny` | `division_by_zero`, `unreachable_route_arm`, `empty_infinite_loop` |
| **`suspicious`** | `warn` | `self_assignment`, `tautological_comparison`, `missing_operation_emit` |
| **`style`** | `warn` | `redundant_mut`, `legacy_comment`, `naming_convention` |
| **`complexity`** | `warn` | `collapsible_route`, `superfluous_guard_parens` |

### 2.2 Controle de Severidade
- `-W`/`--warn`, `-D`/`--deny`, `-A`/`--allow`, `-F`/`--forbid` aceitam `<lint>` qualificado (`fluxlinter::...`) ou `<categoria>`.

---

## 3. Especificação de Entradas e Opções de Linha de Comando

| Flag Curta | Flag Longa | Argumento | Padrão | Descrição |
|---|---|---|---|---|
| `-W` | `--warn` | `<lint\|cat>` | — | Trata lint ou categoria como warning |
| `-D` | `--deny` | `<lint\|cat>` | — | Trata lint ou categoria como erro (exit code `1`) |
| `-A` | `--allow` | `<lint\|cat>` | — | Silencia o lint ou categoria |
| `-F` | `--forbid` | `<lint\|cat>` | — | Proibição irrevogável do lint ou categoria |
| `-f` | `--fix` | *nenhum* | `false` | Aplica correções seguras no disco |
| `-d` | `--diff` | *nenhum* | `false` | Exibe diff proposto sem alterar o disco |
| `-l` | `--list` | *nenhum* | — | Lista todos os 11 lints registrados (`--list-lints`) |
| `-e` | `--explain` | `<lint>` | — | Explica detalhadamente e exemplifica um lint |
| `-r` | `--recursive` | *nenhum* | `false` | Percorre subdiretórios recursivamente |
| `-h` | `--help` | *nenhum* | — | Exibe o manual de ajuda |
| `-v` | `--version` | *nenhum* | — | Exibe a versão (`fluxlinter version 1.2.0`) |

---

## 4. Especificação de Retornos e Saídas

### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Sucesso** | Sem violações com nível `deny` |
| `1` | **Erro de Lint** | Uma ou mais regras `deny` disparadas |

---

## 5. Exemplos Canônicos de Uso

```powershell
fluxlinter examples\Canon\ExampleOfRoute.flux
fluxlinter -D style src\* -r
fluxlinter -d -r src\tools
fluxlinter --explain fluxlinter::redundant_mut
fluxlinter --list
```
