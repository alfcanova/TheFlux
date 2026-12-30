# 🕸️ `fluxwas` — fluxwas — Toolchain WebAssembly Unificada (W3C 1.0 / 2.0 / 3.0)

> **Binário Canônico**: `bin/fluxwas.exe (Windows) / bin/fluxwas (Linux)`  
> **Código-Fonte**: [`src/tools/fluxwas/FluxWasTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/FluxWasTool.fdsl)  
> **Versão Oficial**: `v1.2.0`  
> **Status**: ✅ Homologado no ecossistema TheFlux v1.2.0

---

## 1. Visão Geral e Funcionalidades

O **`fluxwas`** é a toolchain unificada de linha de comando para **WebAssembly 1.0, 2.0 e 3.0** escrita 100% em TheFlux ([`fluxwas.flux`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/fluxwas.flux) + [`FluxWasTool.fdsl`](file:///D:/Projetos/TheFlux/src/tools/fluxwas/FluxWasTool.fdsl)), integrando diretamente os compiladores, montadores/desmontadores WAT↔WASM, validadores estruturais/normativos e VMs nativas (`Was1Vm`, `Was2Vm`, `Was3Vm`) da `CompilerLib`.

Ele oferece 7 subcomandos para compilar `.flux`/`.fdsl`, validar `.wasm`/`.wat`, executar módulos WASI/host no runtime interno, desmontar/montar entre `.wat` e `.wasm`, inspecionar seções e testar roundtrips completos sem depender de ferramentas externas.

---

## 2. Modos de Operação e Arquitetura

### 2.1 Os 7 Subcomandos Oficiais
| Subcomando | Entrada Suportada | Função |
|---|---|---|
| `compile` | `.flux` / `.fdsl` | Compila diretamente para `.wasm` e/ou `.wat` equivalente a `fluxc --target was-?.0` |
| `validate` | `.wasm` / `.wat` / `.flux` | Executa validação normativa W3C 1.0, 2.0 ou 3.0 (incluindo perfis WA-3.0) |
| `run` | `.wasm` / `.wat` / `.flux` | Executa diretamente na VM interna correspondente (`Was1Vm`, `Was2Vm` ou `Was3Vm`) |
| `wat2was` | `.wat` | Monta código texto WAT para binário `.wasm` validado |
| `was2wat` | `.wasm` | Desmonta binário `.wasm` para texto `.wat` canônico |
| `inspect` | `.wasm` / `.wat` / `.flux` | Inspeciona seções, assinaturas, capacidades W3C e seção custom `'name'` |
| `roundtrip` | `.wasm` / `.wat` / `.flux` | Executa ida e volta `was → wat → was`, validando e comparando paridade de execução |

---

## 3. Especificação de Entradas e Opções de Linha de Comando

| Opção / Flag | Argumento | Padrão | Descrição |
|---|---|---|---|
| `--was-version`, `--std`, `-s` | `<1.0\|2.0\|3.0\|auto>` | `auto` | Seleciona versão alvo W3C WebAssembly |
| `--profile`, `--was-profile` | `<auto\|full\|linear\|deterministic>` | `auto` | Perfil de validação/execução WA-3.0 |
| `--mvp-single-result` | *nenhum* | `false` | Impõe restrição MVP `\|results\| <= 1` (WA-1.0) |
| `--wat` | *nenhum* | `false` | Em `compile`, emite somente `.wat` |
| `--emit-wat` | *nenhum* | `false` | Em `compile`, emite `.wat` junto com `.wasm` |
| `--no-wasm-names` | *nenhum* | `false` | Omite geração da seção custom `'name'` |
| `--no-run` | *nenhum* | `false` | Pula execução ao executar `roundtrip` |
| `--stdin` | `<texto>` | `""` | Injeta entrada padrão em `run` / `roundtrip` |
| `-o`, `--output` | `<caminho>` | *auto* | Arquivo ou prefixo de saída |
| `-v`, `--version` | *nenhum* | — | Exibe `fluxwas version 1.2.0` |
| `-h`, `--help` | *nenhum* | — | Exibe ajuda completa |

---

## 4. Especificação de Retornos e Saídas

### 4.1 Códigos de Término (Exit Codes)
| Código de Saída | Significado | Condição |
|:---:|---|---|
| `0` | **Sucesso** | Módulo compilado, válido, inspecionado ou executado com êxito |
| `1` | **Erro / Validação Reprovada** | Versão inválida, arquivo ausente, erro W3C ou divergência no roundtrip |

---

## 5. Exemplos Canônicos de Uso

```powershell
fluxwas compile -s 3.0 --emit-wat examples\Canon\ExampleOfArithmetic.flux -o build\arith
fluxwas validate -s 3.0 build\arith.wasm
fluxwas run -s 3.0 build\arith.wasm
fluxwas was2wat build\arith.wasm -o build\arith_dis.wat
fluxwas roundtrip -s 2.0 build\arith.wasm
```
