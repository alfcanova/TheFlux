# 🛠️ `fluxfmt` — fluxfmt — Utilitário de Formatação Canônica de Código TheFlux

> **Binário Canônico**: `bin/fluxfmt.exe (Windows) / bin/fluxfmt (Linux)`  
> **Código-Fonte**: [`src/tools/fluxfmt/fluxfmt.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxfmt/fluxfmt.flux)  
> **Versão Oficial**: `v1.2.0`  
> **Status**: ✅ Homologado no ecossistema TheFlux v1.2.0

---

## 1. Visão Geral e Funcionalidades

O **`fluxfmt`** é o formatador oficial de código-fonte da linguagem TheFlux, garantindo formatação determinística em arquivos `.flux` e `.fdsl`.

Ele impõe as regras canônicas da versão `1.2.0`:
1. **Indentação Estrita de 3 Espaços**: Cada nível de bloco recebe exatamente **3 espaços** (`depth * 3`), com proibição estrita de tabulações (`\t`).
2. **Normalização de Comentários**: Converte `#` isolados em `#L` preservando blocos `#B ... B#` e docstrings `#D ... D#`.
3. **Simplificação de Guardas (`--simplify`)**: Remove parênteses supérfluos em cláusulas `route` (ex.: `(x > 0) ==>` → `x > 0 ==>`).
4. **Higiene de Fim de Linha e Espaços**: Remove trailing whitespace e normaliza quebras de linha.

---

## 2. Modos de Operação e Arquitetura

### 2.1 Modos de Operação
- **Verificação (`-l` / `--list`)**: Lista caminhos fora do padrão canônico (retorna exit code `1` se houver divergências).
- **Diff (`-d` / `--diff`)**: Imprime diff unificado (`---` / `+++` / `@@`) sem gravar em disco.
- **Escrita (`-w` / `--write`)**: Reescreve apenas os arquivos modificados.
- **Simplificação (`-s` / `--simplify`)**: Simplifica parênteses redundantes e comentários legados.

---

## 3. Especificação de Entradas e Opções de Linha de Comando

| Flag Curta | Flag Longa | Argumento | Padrão | Descrição |
|---|---|---|---|---|
| `-w` | `--write` | *nenhum* | `false` | Reescreve o arquivo fonte no disco se houver mudanças |
| `-d` | `--diff` | *nenhum* | `false` | Exibe diff unificado sem alterar o disco |
| `-l` | `--list` | *nenhum* | `false` | Lista arquivos fora do padrão canônico |
| `-s` | `--simplify` | *nenhum* | `false` | Simplifica `#` → `#L` e parênteses supérfluos em rotas |
| `-e` | `--all-errors` | *nenhum* | `false` | Reporta todos os erros léxicos/estruturais sem abortar cedo |
| `-r` | `--recursive` | *nenhum* | `false` | Percorre subdiretórios recursivamente |
| `-h` | `--help` | *nenhum* | — | Exibe o manual de ajuda |
| `-v` | `--version` | *nenhum* | — | Exibe a versão (`fluxfmt version 1.2.0`) |

---

## 4. Especificação de Retornos e Saídas

### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Conforme / Sucesso** | Código já formatado ou reescrito com sucesso |
| `1` | **Divergência ou Erro** | Arquivos fora do padrão em `-l`, ou erro estrutural/léxico |

---

## 5. Exemplos Canônicos de Uso

```powershell
fluxfmt -l -r src\*
fluxfmt -d examples\Canon\ExampleOfRoute.flux
fluxfmt -s -w src\tools\fluxfmt\fluxfmt.flux
```
