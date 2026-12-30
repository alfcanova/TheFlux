#!/usr/bin/env python3
"""Validador Estrito e Gerador Bilíngue de Catálogo de Erros TheFlux (v1.2.0).

Substitui o antigo fluxo Python protótipo (`flux_proto`):
  1. Valida todos os blocos `errors:` em `docs/pt_BR/keywords/KW_*.yaml` e
     `docs/en/keywords/KW_*.yaml` (campos obrigatórios com `hint:` não vazio,
     códigos/mnemônicos únicos, faixas de família válidas e paridade 1:1 PT<->EN).
  2. Faz validação cruzada com `src/CompilerLib/semantic/DiagnosticCatalog.fdsl`
     garantindo que todo código canônico de família tratado pelo compilador
     self-hosted conste nos YAMLs.
  3. Extrai códigos de legado `E0001..E0010` (`DiagnosticCatalog.fdsl`) e tabela
     formal `diagnostic_code` (`docs/pt_BR/TheFlux.ebnf`) para apêndice.
  4. Gera/atualiza `docs/pt_BR/Errors.md` e `docs/en/Errors.md`.

Uso:
  python scripts/docs/sync_errors_catalog.py
  python scripts/docs/sync_errors_catalog.py --validate-only
  python scripts/docs/sync_errors_catalog.py --verify
"""
from __future__ import annotations

import argparse
import re
import sys
from collections import defaultdict
from pathlib import Path

import yaml

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8")

ROOT_DIR = Path(__file__).resolve().parent.parent.parent
PT_KW_DIR = ROOT_DIR / "docs" / "pt_BR" / "keywords"
EN_KW_DIR = ROOT_DIR / "docs" / "en" / "keywords"
PT_OUT = ROOT_DIR / "docs" / "pt_BR" / "Errors.md"
EN_OUT = ROOT_DIR / "docs" / "en" / "Errors.md"
DIAG_CATALOG_FDSL = ROOT_DIR / "src" / "CompilerLib" / "semantic" / "DiagnosticCatalog.fdsl"
EBNF_PATH = ROOT_DIR / "docs" / "pt_BR" / "TheFlux.ebnf"

FAMILY_ORDER = ["LEX", "SYN", "IMP", "SEM", "TYP", "OWN", "CON", "RT", "POLY"]
FAMILY_RANGES: dict[str, list[tuple[int, int]]] = {
    "LEX": [(1, 99)],
    "SYN": [(100, 199)],
    "IMP": [(200, 299)],
    "SEM": [(1, 99), (300, 399)],
    "TYP": [(400, 499)],
    "OWN": [(500, 599)],
    "CON": [(600, 699)],
    "RT": [(700, 799)],
    "POLY": [(1, 99)],
}
CODE_RE = re.compile(r"^([A-Z]{2,4})(\d{3})$")
REQUIRED_FIELDS = (
    "code",
    "mnemonic",
    "severity",
    "trigger",
    "message",
    "hint",
    "example_bad",
    "example_good",
)

FAMILY_META = {
    "pt": {
        "LEX": ("0xx", "001–099", "Léxico e Tokenização", "Delimitadores não terminados, caracteres inválidos fora da faixa ASCII, tabulações proibidas (`\\t`), formatação numérica literal e capitalização booleana (`LEX010`).", "Erros relacionados a literais, delimitadores, indentação e tokens léxicos."),
        "SYN": ("1xx", "100–199", "Sintático e Estrutura Gramatical", "Tokens inesperados, delimitadores não balanceados, formas canônicas de coleções (`tensor`, `list`, `set`), ausência do conector `==>` e declarações inválidas.", "Erros estruturais de análise sintática e formas gramaticais."),
        "IMP": ("2xx", "200–299", "Módulos e Resolução de Importações", "Arquivo `.fdsl` não encontrado, dependências cíclicas entre módulos, violação de operações privadas (`_op`) e colisão de aliases.", "Erros de resolução de módulos `use` e visibilidade entre `.fdsl`."),
        "SEM": ("3xx / 0xx", "016–019, 300–399", "Análise Semântica, FFI e Segurança", "Convenções de nomenclatura (*PascalCase*, *camelCase*, *snake_case*, *SCREAMING_SNAKE*), inicializadores obrigatórios, contratos (`impl`), guardas `unsafe` (`SEM017`), restrições WebAssembly de CPU/SO (`SEM018`, `SEM019`) e modo freestanding (`SEM016`).", "Regras semânticas de escopo, convenções, segurança `unsafe` e alvos."),
        "TYP": ("4xx", "400–499", "Sistema de Tipos e Tipagem Estática", "Matriz de incompatibilidades direcionais (ex.: `int` recebendo `float` vs `float` recebendo `complex`), retorno de `emit` e coerções inválidas.", "Incompatibilidades estáticas entre tipos primitivos, compostos e retornos."),
        "OWN": ("5xx", "500–599", "Posse de Memória (*Ownership*) e Mutabilidade", "Reatribuição a variáveis ou campos imutáveis (`imut`), leitura pós-movimentação (`use-after-move`), conflitos de empréstimo mutável (`borrow`) e coleções imutáveis.", "Violações de posse de memória, empréstimos e imutabilidade."),
        "CON": ("6xx", "600–699", "Concorrência, Atores e Máquinas de Estado (*FSM*)", "Transições inválidas em FSM, envio em canais fechados e estouro de caixa de mensagens de agentes.", "Erros de concorrência, canais e máquinas de estado."),
        "RT": ("7xx", "700–799", "Tempo de Execução Nativa (*Runtime*)", "Divisão por zero, acessos fora de faixa em coleções 1-based, cota de descompressão (`DecompressQuota`), estouro de pilha, memória insuficiente e domínio matemático.", "Falhas detectadas em tempo de execução nos alvos nativos e VMs."),
        "POLY": ("8xx / POLY", "001–003", "Unidades Estrangeiras e Interoperabilidade Poliglota", "Detecção de toolchains nativas ausentes no PATH (`POLY001`), erros de compilação/ABI de código estrangeiro (`POLY002`) e bloqueio explícito em alvos WebAssembly (`POLY003`).", "Diagnósticos do subsistema poliglota real (`foreign`, `inline`, `extern file`)."),
    },
    "en": {
        "LEX": ("0xx", "001–099", "Lexical Analysis and Tokenization", "Unterminated strings/comments, invalid non-ASCII characters, forbidden tabs (`\\t`), numeric literal formatting, and lowercase boolean enforcement (`LEX010`).", "Diagnostics covering literals, delimiters, indentation, and lexical tokens."),
        "SYN": ("1xx", "100–199", "Syntax and Grammatical Structure", "Unexpected tokens, unbalanced delimiters, canonical collection syntax (`tensor`, `list`, `set`), missing `==>` connector, and malformed declarations.", "Structural syntax analysis errors and grammar violations."),
        "IMP": ("2xx", "200–299", "Modules and Import Resolution", "Missing `.fdsl` files, cyclic dependencies, private operation access violations (`_op`), and alias collisions.", "Module loading, visibility, and `use` resolution errors."),
        "SEM": ("3xx / 0xx", "016–019, 300–399", "Semantic Analysis, FFI, and Target Guards", "Naming conventions (*PascalCase*, *camelCase*, *snake_case*, *SCREAMING_SNAKE*), required `imut` initializers, contract completeness, `unsafe` block guard (`SEM017`), WebAssembly CPU/host guards (`SEM018`, `SEM019`), and freestanding mode (`SEM016`).", "Semantic rules covering scope, conventions, `unsafe` boundaries, and target guards."),
        "TYP": ("4xx", "400–499", "Type System and Static Typing", "Directional type-mismatch matrix (e.g., `int` receiving `float` vs `float` receiving `complex`), `emit` return compatibility, and invalid casts.", "Static type incompatibilities across primitives, structs, and operation outputs."),
        "OWN": ("5xx", "500–599", "Memory Ownership and Mutability", "Reassignment to immutable variables/fields (`imut`), use-after-move, exclusive borrow conflicts, and forbidden immutable dynamic collections.", "Ownership, borrowing, and immutability constraint violations."),
        "CON": ("6xx", "600–699", "Concurrency, Actors, and State Machines (FSM)", "Invalid FSM transitions, sending on closed channels, and agent mailbox overflows.", "Concurrency, channel lifecycle, and state-machine errors."),
        "RT": ("7xx", "700–799", "Native Runtime Execution", "Division by zero, 1-based collection out-of-bounds, decompression quota exhaustion (`DecompressQuota`), stack overflow, OOM, and math domain bounds.", "Runtime failures trapped across native binaries, FVM v2, and WebAssembly VMs."),
        "POLY": ("8xx / POLY", "001–003", "Foreign Units and Polyglot Toolchains", "Missing native compiler toolchain on host PATH (`POLY001`), foreign source compilation or C-ABI invocation failure (`POLY002`), and target rejection on WebAssembly (`POLY003`).", "Diagnostics from the real polyglot subsystem (`foreign`, `inline`, `extern file`)."),
    },
}


def sort_key(entry: dict) -> tuple[int, int, str]:
    code = entry["code"]
    m = CODE_RE.match(code)
    assert m
    fam, num = m.group(1), int(m.group(2))
    fam_idx = FAMILY_ORDER.index(fam) if fam in FAMILY_ORDER else len(FAMILY_ORDER)
    return (fam_idx, num, code)


def sanitize_inline(text: str) -> str:
    return (
        str(text)
        .strip()
        .replace("\t", "\\t")
        .replace("\r\n", " ")
        .replace("\n", " ")
        .replace("|", "\\|")
    )


def sanitize_block(text: str) -> str:
    return str(text).replace("\t", "\\t").rstrip()


def load_yaml_errors(kw_dir: Path, lang_label: str) -> tuple[list[dict], list[str]]:
    errors_out: list[dict] = []
    problems: list[str] = []
    seen_codes: dict[str, str] = {}
    seen_mnemonics: dict[str, str] = {}

    for yml_path in sorted(kw_dir.glob("KW_*.yaml")):
        if yml_path.name == "KW_index.yaml":
            continue
        with open(yml_path, "r", encoding="utf-8") as f:
            data = yaml.safe_load(f) or {}

        err_list = data.get("errors") or []
        for idx, item in enumerate(err_list, start=1):
            if not isinstance(item, dict):
                problems.append(f"[{lang_label}] {yml_path.name} erro #{idx}: entrada não é dicionário.")
                continue

            for req in REQUIRED_FIELDS:
                val = item.get(req)
                if val is None or str(val).strip() == "":
                    problems.append(f"[{lang_label}] {yml_path.name} ({item.get('code', f'#{idx}')}): campo obrigatório '{req}' ausente ou vazio.")

            code = str(item.get("code", "")).strip()
            mnemonic = str(item.get("mnemonic", "")).strip()
            severity = str(item.get("severity", "Error")).strip()
            m = CODE_RE.match(code)
            if not m:
                problems.append(f"[{lang_label}] {yml_path.name}: código inválido '{code}' (esperado [A-Z]{{2,4}}\\d{{3}}).")
                continue

            fam, num = m.group(1), int(m.group(2))
            if fam not in FAMILY_RANGES:
                problems.append(f"[{lang_label}] {yml_path.name}: família desconhecida '{fam}' no código '{code}'.")
            else:
                if not any(lo <= num <= hi for lo, hi in FAMILY_RANGES[fam]):
                    problems.append(f"[{lang_label}] {yml_path.name}: código '{code}' fora da faixa permitida para '{fam}'.")

            if code in seen_codes:
                problems.append(f"[{lang_label}] código duplicado '{code}' em {yml_path.name} (já definido em {seen_codes[code]}).")
            else:
                seen_codes[code] = yml_path.name

            if mnemonic in seen_mnemonics:
                problems.append(f"[{lang_label}] mnemônico duplicado '{mnemonic}' em {yml_path.name} (já definido em {seen_mnemonics[mnemonic]}).")
            else:
                seen_mnemonics[mnemonic] = yml_path.name

            if severity not in {"Error", "Warning", "Suggestion"}:
                problems.append(f"[{lang_label}] {yml_path.name} ({code}): severidade inválida '{severity}'.")

            enriched = dict(item)
            enriched["code"] = code
            enriched["mnemonic"] = mnemonic
            enriched["severity"] = severity
            enriched["_family"] = fam
            enriched["_source_file"] = yml_path.name
            errors_out.append(enriched)

    errors_out.sort(key=sort_key)
    return errors_out, problems


def parse_compiler_catalog() -> tuple[list[tuple[str, str]], list[str]]:
    """Extrai códigos E0001..E0010 e diagnósticos de família de DiagnosticCatalog.fdsl."""
    if not DIAG_CATALOG_FDSL.exists():
        return [], []
    text = DIAG_CATALOG_FDSL.read_text(encoding="utf-8")

    legacy_e: list[tuple[str, str]] = []
    for m in re.finditer(r'code == "(E\d{4})" ==> \{\s*emit\(nice,\s*"([^"]+)"', text):
        code, desc = m.group(1), m.group(2)
        if desc.startswith(f"{code}: "):
            desc = desc[len(code) + 2:]
        legacy_e.append((code, desc))

    family_codes: list[str] = sorted(set(re.findall(r'code == "((?:LEX|SYN|IMP|SEM|TYP|OWN|CON|RT|POLY)\d{3})"', text)))
    return legacy_e, family_codes


def parse_ebnf_diagnostics() -> list[str]:
    if not EBNF_PATH.exists():
        return []
    text = EBNF_PATH.read_text(encoding="utf-8")
    idx = text.find("diagnostic_code")
    if idx < 0:
        return []
    block = text[idx:]
    end = block.find(";")
    if end > 0:
        block = block[:end]
    return re.findall(r'"([A-Z]{2,4}\d{3})"', block)


def validate_all() -> tuple[list[dict], list[dict], list[str]]:
    pt_errors, probs_pt = load_yaml_errors(PT_KW_DIR, "PT")
    en_errors, probs_en = load_yaml_errors(EN_KW_DIR, "EN")
    problems = probs_pt + probs_en

    pt_map = {e["code"]: e for e in pt_errors}
    en_map = {e["code"]: e for e in en_errors}

    only_pt = sorted(set(pt_map) - set(en_map))
    only_en = sorted(set(en_map) - set(pt_map))
    for c in only_pt:
        problems.append(f"Paridade: código '{c}' existe apenas em docs/pt_BR/keywords/ ({pt_map[c]['_source_file']}).")
    for c in only_en:
        problems.append(f"Paridade: código '{c}' existe apenas em docs/en/keywords/ ({en_map[c]['_source_file']}).")

    for c in sorted(set(pt_map) & set(en_map)):
        if pt_map[c]["mnemonic"] != en_map[c]["mnemonic"]:
            problems.append(f"Paridade [{c}]: mnemonic diverge PT='{pt_map[c]['mnemonic']}' vs EN='{en_map[c]['mnemonic']}'.")
        if pt_map[c]["severity"] != en_map[c]["severity"]:
            problems.append(f"Paridade [{c}]: severity diverge PT='{pt_map[c]['severity']}' vs EN='{en_map[c]['severity']}'.")

    _, fdsl_codes = parse_compiler_catalog()
    for c in fdsl_codes:
        if c not in pt_map:
            problems.append(f"CompilerLib: código '{c}' tratado em DiagnosticCatalog.fdsl está ausente dos YAMLs.")

    return pt_errors, en_errors, problems


def render_markdown(lang: str, errors: list[dict], legacy_e: list[tuple[str, str]], ebnf_codes: list[str]) -> str:
    is_pt = lang == "pt"
    total = len(errors)
    yaml_files = sorted({e["_source_file"] for e in errors})
    by_fam: dict[str, list[dict]] = defaultdict(list)
    for e in errors:
        by_fam[e["_family"]].append(e)

    meta_map = FAMILY_META["pt" if is_pt else "en"]
    lines: list[str] = []

    if is_pt:
        lines.extend([
            "# 📋 Catálogo Oficial e Arquitetura de Diagnósticos e Erros — TheFlux",
            "",
            f"> **Status**: ✅ Sincronizado em `v1.2.0` ({total} diagnósticos em YAML + {len(legacy_e)} códigos legados em `CompilerLib`)",
            f"> **Fonte da Verdade**: [`docs/pt_BR/keywords/KW_*.yaml`](keywords/) & [`DiagnosticCatalog.fdsl`](../../src/CompilerLib/semantic/DiagnosticCatalog.fdsl)",
            f"> **Objetivo**: Documentação autoritativa da arquitetura de diagnósticos do compilador self-hosted TheFlux, convenções de erro, catálogo completo dos **{total} códigos oficiais** com dicas prescritivas (`hint:`) e mapeamento EBNF.",
            "",
            "---",
            "",
            "## 🎯 1. Escopo e Diretrizes de Design do Sistema de Erros",
            "",
            "### 1.1 Cobertura Universal das 9 Famílias de Erro",
            "A linguagem TheFlux categoriza todos os problemas léxicos, sintáticos, semânticos, de tipos, posse, concorrência, runtime e interoperabilidade poliglota em **9 famílias canônicas**:",
            "",
            "| Classe | Família | Faixa | Descrição | Principais Responsabilidades |",
            "| :---: | :--- | :---: | :--- | :--- |",
        ])
    else:
        lines.extend([
            "# 📋 Official Architecture & Diagnostic Errors Catalog — TheFlux",
            "",
            f"> **Status**: ✅ Synchronized on `v1.2.0` ({total} YAML diagnostics + {len(legacy_e)} legacy codes in `CompilerLib`)",
            f"> **Single Source of Truth**: [`docs/en/keywords/KW_*.yaml`](keywords/) & [`DiagnosticCatalog.fdsl`](../../src/CompilerLib/semantic/DiagnosticCatalog.fdsl)",
            f"> **Objective**: Authoritative reference of the self-hosted TheFlux compiler diagnostic architecture, error conventions, complete catalog of all **{total} official codes** with prescriptive hints (`hint:`), and EBNF diagnostic mapping.",
            "",
            "---",
            "",
            "## 🎯 1. Scope and Design Guidelines for the Error System",
            "",
            "### 1.1 Universal Coverage Across the 9 Error Families",
            "TheFlux categorizes all lexical, syntactic, semantic, type, ownership, concurrency, runtime, and polyglot compilation/execution issues across **9 canonical families**:",
            "",
            "| Class | Family | Range | Description | Primary Responsibilities |",
            "| :---: | :--- | :---: | :--- | :--- |",
        ])

    for fam in FAMILY_ORDER:
        cls_id, rng, title, desc, _ = meta_map[fam]
        lines.append(f"| **{cls_id}** | **`{fam}`** | `{rng}` | {title} | {desc} |")

    if is_pt:
        lines.extend([
            "",
            "### 1.2 Princípio da Expectativa Violada",
            "A organização das mensagens de erro e códigos segue o **Princípio da Expectativa Violada**: o código e a documentação residem na palavra-chave ou entidade que **estabeleceu a regra esperada** (`unsafe` para `SEM017`, `extern` para `SEM019`, `inline` para `SEM018`, `foreign` para `POLY001..003`, `program` para `SEM016`).",
            "",
            "### 1.3 Formato Canônico dos Diagnósticos",
            "Todas as ferramentas e estágios do compilador nativo [`bin/fluxc`](../../src/main.flux) emitem diagnósticos estruturados no formato padrão:",
            "",
            "```text",
            "<arquivo>:<linha>,<coluna> -> [<CÓDIGO> - <MNEMÔNICO>]: <MENSAGEM>",
            "  💡 Dica: <texto acionável orientando a correção>",
            "```",
            "",
            "---",
            "",
            "## ⚡ 2. Arquitetura Self-Hosted em FDSL e Validação em CI",
            "",
            "Na versão **1.2.0**, o antigo protótipo Python (`flux_proto`) foi substituído integralmente pelo compilador self-hosted em TheFlux ([`src/CompilerLib/`](../../src/CompilerLib/)) e pelo runtime nativo 100% Rust ([`runtime/crates/fluxrt/`](../../runtime/crates/fluxrt/)):",
            "",
            "1. **Catálogo Declarativo Bilíngue**: Todas as especificações de erro (com `trigger`, `message`, `hint`, `example_bad` e `example_good`) residem em [`docs/pt_BR/keywords/KW_*.yaml`](keywords/) e [`docs/en/keywords/KW_*.yaml`](keywords/).",
            "2. **Compilador Self-Hosted (`CompilerLib`)**: [`DiagnosticCatalog.fdsl`](../../src/CompilerLib/semantic/DiagnosticCatalog.fdsl) provê as operações nativas `diagnosticCreate`, `diagnosticFormat`, `diagnosticExplain`, `diagnosticGetHeader`, `diagnosticGetHint`, `diagnosticGetMnemonic` e `diagnosticGetMessage` consumidas por [`src/main.flux`](../../src/main.flux), além dos módulos de análise (`SemanticCore.fdsl`, `PolyglotToolchain.fdsl`, `ForeignUnitExtractor.fdsl`, `Was*Lowering.fdsl`, `VmCompiler.fdsl`, `InterpBackend.fdsl`).",
            "3. **Validador Automatizado ([`scripts/docs/sync_errors_catalog.py`](../../scripts/docs/sync_errors_catalog.py))**: Em tempo de build de documentação (`build_docs.py`), verifica paridade 1:1 PT↔EN, obrigatoriedade de `hint:` em 100% dos códigos, unicidade global e consistência com `DiagnosticCatalog.fdsl`, regerando `docs/pt_BR/Errors.md` e `docs/en/Errors.md`.",
            "4. **Autoajuda CLI (`fluxc --explain`)**: `bin\\fluxc.exe --explain SEM017` exibe instantaneamente a explicação oficial e dica prescritiva no terminal.",
            "",
            "---",
            "",
            "## 📐 3. Estrutura Padrão da Seção `errors:` nos Arquivos YAML",
            "",
            "Cada arquivo `KW_*.yaml` que define erros utiliza os seguintes campos obrigatórios:",
            "- `code`: Código no padrão `<FAMÍLIA><3 dígitos>` (ex: `LEX003`, `SEM017`, `POLY001`, `TYP401`).",
            "- `mnemonic`: Nome canônico em `SCREAMING_SNAKE_CASE`.",
            "- `severity`: `Error`, `Warning` ou `Suggestion`.",
            "- `trigger`: Condição exata de disparo no compilador/runtime.",
            "- `message`: Mensagem canônica emitida pelo compilador.",
            "- `hint`: **Campo obrigatório**. Ação corretiva objetiva para o desenvolvedor.",
            "- `example_bad` / `example_good`: Exemplos mínimos reproduzindo falha e correção.",
            "",
            "---",
            "",
            f"## 📊 4. Matriz Resumida dos {total} Erros Catalogados (Por Família)",
            "",
            "| Código | Mnemônico | Severidade | Mensagem Padrão | Arquivo Fonte |",
            "| :--- | :--- | :---: | :--- | :--- |",
        ])
    else:
        lines.extend([
            "",
            "### 1.2 Principle of Violated Expectation",
            "Diagnostics follow the **Principle of Violated Expectation**: each code resides on the keyword YAML defining the expected rule (`unsafe` for `SEM017`, `extern` for `SEM019`, `inline` for `SEM018`, `foreign` for `POLY001..003`, `program` for `SEM016`).",
            "",
            "### 1.3 Canonical Diagnostic Format",
            "All compiler stages in [`bin/fluxc`](../../src/main.flux) and runtimes format diagnostics in a uniform structure:",
            "",
            "```text",
            "<file>:<line>,<col> -> [<CODE> - <MNEMONIC>]: <MESSAGE>",
            "  💡 Hint: <actionable text guiding remediation>",
            "```",
            "",
            "---",
            "",
            "## ⚡ 2. Self-Hosted FDSL Architecture and CI Validation",
            "",
            "In **v1.2.0**, the historical Python prototype (`flux_proto`) is completely superseded by the self-hosted compiler in [`src/CompilerLib/`](../../src/CompilerLib/) and the pure-Rust native runtime in [`runtime/crates/fluxrt/`](../../runtime/crates/fluxrt/):",
            "",
            "1. **Bilingual Declarative Catalog**: Canonical error definitions (`trigger`, `message`, `hint`, `example_bad`, `example_good`) live in [`docs/pt_BR/keywords/KW_*.yaml`](keywords/) and [`docs/en/keywords/KW_*.yaml`](keywords/).",
            "2. **Self-Hosted Compiler (`CompilerLib`)**: [`DiagnosticCatalog.fdsl`](../../src/CompilerLib/semantic/DiagnosticCatalog.fdsl) implements `diagnosticCreate`, `diagnosticFormat`, `diagnosticExplain`, `diagnosticGetHeader`, `diagnosticGetHint`, `diagnosticGetMnemonic`, and `diagnosticGetMessage` consumed by [`src/main.flux`](../../src/main.flux), alongside semantic/lowering checkers (`SemanticCore.fdsl`, `PolyglotToolchain.fdsl`, `ForeignUnitExtractor.fdsl`, `Was*Lowering.fdsl`, `VmCompiler.fdsl`, `InterpBackend.fdsl`).",
            "3. **Automated Catalog Validator ([`scripts/docs/sync_errors_catalog.py`](../../scripts/docs/sync_errors_catalog.py))**: Runs inside `build_docs.py` to enforce 1:1 PT↔EN parity, 100% mandatory `hint:` fields, global uniqueness, and consistency with `DiagnosticCatalog.fdsl`, regenerating `docs/pt_BR/Errors.md` and `docs/en/Errors.md`.",
            "4. **CLI Self-Help (`fluxc --explain`)**: `bin\\fluxc.exe --explain SEM017` prints instant actionable guidance directly in the terminal.",
            "",
            "---",
            "",
            "## 📐 3. Standard Structure of the YAML `errors:` Section",
            "",
            "Every `KW_*.yaml` declaring diagnostics requires all of the following fields:",
            "- `code`: Standard `<FAMILY><3 digits>` identifier (e.g., `LEX003`, `SEM017`, `POLY001`, `TYP401`).",
            "- `mnemonic`: Canonical `SCREAMING_SNAKE_CASE` constant name.",
            "- `severity`: `Error`, `Warning`, or `Suggestion`.",
            "- `trigger`: Exact trigger condition in compiler/runtime.",
            "- `message`: Canonical compiler message.",
            "- `hint`: **Mandatory**. Concrete corrective action.",
            "- `example_bad` / `example_good`: Minimal reproduction and fix snippets.",
            "",
            "---",
            "",
            f"## 📊 4. Summary Matrix of {total} Cataloged Errors (By Family)",
            "",
            "| Code | Mnemonic | Severity | Default Message | Source File |",
            "| :--- | :--- | :---: | :--- | :--- |",
        ])

    for e in errors:
        sf = e["_source_file"]
        lines.append(
            f"| `{e['code']}` | `{e['mnemonic']}` | {e['severity']} | {sanitize_inline(e['message'])} | [`{sf}`](keywords/{sf}) |"
        )

    lines.extend(["", "---", ""])
    if is_pt:
        lines.append("## 🔬 5. Detalhamento Analítico Completo dos Diagnósticos")
    else:
        lines.append("## 🔬 5. Detailed Analytical Reference for All Diagnostics")

    for fam_idx, fam in enumerate(FAMILY_ORDER):
        fam_errs = by_fam.get(fam, [])
        if not fam_errs:
            continue
        cls_id, rng, title, _, subtitle = meta_map[fam]
        lines.append("")
        if is_pt:
            lines.append(f"### 5.{fam_idx} Família `{fam}` ({rng}) — {title}")
            lines.append("")
            lines.append(f"*{subtitle} Total de diagnósticos catalogados: {len(fam_errs)}.*")
        else:
            lines.append(f"### 5.{fam_idx} Family `{fam}` ({rng}) — {title}")
            lines.append("")
            lines.append(f"*{subtitle} Cataloged diagnostics: {len(fam_errs)}.*")

        for e in fam_errs:
            sf = e["_source_file"]
            lines.append("")
            lines.append(f"#### `{e['code']}` — `{e['mnemonic']}`")
            if is_pt:
                lines.extend([
                    f"* **Severidade**: `{e['severity']}`",
                    f"* **Arquivo Fonte**: [`{sf}`](keywords/{sf})",
                    f"* **Gatilho**: {sanitize_inline(e['trigger'])}",
                    f"* **Mensagem Padrão**: *\"{sanitize_inline(e['message'])}\"*",
                    f"* **Dica de Correção**: 💡 {sanitize_inline(e['hint'])}",
                    "",
                    "**Exemplo Incorreto:**",
                    "```theflux",
                    sanitize_block(e["example_bad"]),
                    "```",
                    "",
                    "**Exemplo Corrigido:**",
                    "```theflux",
                    sanitize_block(e["example_good"]),
                    "```",
                ])
            else:
                lines.extend([
                    f"* **Severity**: `{e['severity']}`",
                    f"* **Source File**: [`{sf}`](keywords/{sf})",
                    f"* **Trigger**: {sanitize_inline(e['trigger'])}",
                    f"* **Default Message**: *\"{sanitize_inline(e['message'])}\"*",
                    f"* **Resolution Hint**: 💡 {sanitize_inline(e['hint'])}",
                    "",
                    "**Incorrect Example:**",
                    "```theflux",
                    sanitize_block(e["example_bad"]),
                    "```",
                    "",
                    "**Corrected Example:**",
                    "```theflux",
                    sanitize_block(e["example_good"]),
                    "```",
                ])
            lines.extend(["", "---"])

    # Section 6: E0001..E0010 + EBNF diagnostic_code + CLI & Compliance
    lines.append("")
    if is_pt:
        lines.extend([
            "## 🧩 6. Códigos Legados `E0001–E0010`, Referência EBNF e Ferramentas CLI",
            "",
            "### 6.1 Códigos Semânticos Internos (`E0001–E0010` — `CompilerLib`)",
            "Além das 9 famílias padronizadas em YAML, os verificadores internos (`MutabilityChecker.fdsl`, `OwnershipChecker.fdsl`, `TypeChecker.fdsl`, `ContractChecker.fdsl`, `EmitChecker.fdsl`) e [`DiagnosticCatalog.fdsl`](../../src/CompilerLib/semantic/DiagnosticCatalog.fdsl) também mantêm suporte aos códigos históricos `E0001`–`E0010`:",
            "",
            "| Código | Descrição (`DiagnosticCatalog::diagnosticExplain`) | Equivalente Canônico |",
            "| :---: | :--- | :--- |",
        ])
    else:
        lines.extend([
            "## 🧩 6. Internal Codes `E0001–E0010`, EBNF Reference, and CLI Tooling",
            "",
            "### 6.1 Internal Semantic Codes (`E0001–E0010` — `CompilerLib`)",
            "In addition to the 9 YAML-documented families, internal semantic checkers (`MutabilityChecker.fdsl`, `OwnershipChecker.fdsl`, `TypeChecker.fdsl`, `ContractChecker.fdsl`, `EmitChecker.fdsl`) and [`DiagnosticCatalog.fdsl`](../../src/CompilerLib/semantic/DiagnosticCatalog.fdsl) maintain handlers for legacy codes `E0001`–`E0010`:",
            "",
            "| Code | Description (`DiagnosticCatalog::diagnosticExplain`) | Canonical Equivalent |",
            "| :---: | :--- | :--- |",
        ])

    e_equiv = {
        "E0001": "`SEM303`",
        "E0002": "`OWN501`",
        "E0003": "`TYP499`",
        "E0004": "`SEM330` / `SEM331` / `SEM341`",
        "E0005": "`OWN503`",
        "E0006": "`SEM340`",
        "E0007": "`SEM350` / `SEM351`",
        "E0008": "`SEM304`",
        "E0009": "`SEM` (aridade)",
        "E0010": "`IMP201`",
    }
    for code, desc in legacy_e:
        lines.append(f"| `{code}` | {sanitize_inline(desc)} | {e_equiv.get(code, '—')} |")

    ebnf_str = ", ".join(f"`{c}`" for c in ebnf_codes) if ebnf_codes else "`LEX001..007`, `PAR001..008`, `SEM001..019`, `POLY001..003`, `SUG001`"
    if is_pt:
        lines.extend([
            "",
            "### 6.2 Produção `diagnostic_code` em `TheFlux.ebnf`",
            f"A gramática formal [`TheFlux.ebnf`](TheFlux.ebnf) declara a produção `diagnostic_code` contemplando: {ebnf_str}. *(Observação: `PAR001..PAR008` mapeiam para `SYN100..SYN161`, `SEM001..SEM015` para `SEM301..SEM372`/`OWN`/`TYP`, `SEM016` é reservado para modo `--freestanding` e `SUG001` identifica sugestões de estilo.)*",
            "",
            "### 6.3 Comando CLI `fluxc --explain` e Auditoria",
            "```powershell",
            "# Consultar explicação e dica oficial diretamente via compilador nativo:",
            ".\\bin\\fluxc.exe --explain SEM017",
            ".\\bin\\fluxc.exe --explain POLY001",
            ".\\bin\\fluxc.exe --explain RT701",
            "",
            "# Validar catálogo e paridade documental (0 erros, 100% hints):",
            "python scripts/docs/sync_errors_catalog.py --validate-only",
            "python scripts/docs/check_i18n_parity.py",
            "",
            "# Rodar suítes de conformidade (exemplos canônicos e EXPECT_ERROR):",
            "python examples/00_compliance_wast.py --jobs 6",
            "python examples/01_compliance_all.py --ca --jobs 6",
            "python examples/02_compliance_wasmer.py --ca --jobs 6",
            "```",
            "",
            f"---",
            f"",
            f"## ✅ 7. Cobertura por Arquivo Fonte ({len(yaml_files)} arquivos `KW_*.yaml`, {total} códigos)",
            "",
        ])
    else:
        lines.extend([
            "",
            "### 6.2 Formal `diagnostic_code` Production in `TheFlux.ebnf`",
            f"The formal grammar [`TheFlux.ebnf`](TheFlux.ebnf) defines `diagnostic_code` containing: {ebnf_str}. *(Note: `PAR001..PAR008` correspond to `SYN100..SYN161`, `SEM001..SEM015` correspond to `SEM301..SEM372`/`OWN`/`TYP`, `SEM016` is reserved for planned `--freestanding` mode, and `SUG001` denotes style suggestions.)*",
            "",
            "### 6.3 CLI `fluxc --explain` & Verification Commands",
            "```powershell",
            "# Query official explanation and hint directly via native compiler:",
            ".\\bin\\fluxc.exe --explain SEM017",
            ".\\bin\\fluxc.exe --explain POLY001",
            ".\\bin\\fluxc.exe --explain RT701",
            "",
            "# Validate error catalog & bilingual parity (0 failures, 100% hints):",
            "python scripts/docs/sync_errors_catalog.py --validate-only",
            "python scripts/docs/check_i18n_parity.py",
            "",
            "# Run full compliance suites (canonical programs & EXPECT_ERROR fixtures):",
            "python examples/00_compliance_wast.py --jobs 6",
            "python examples/01_compliance_all.py --ca --jobs 6",
            "python examples/02_compliance_wasmer.py --ca --jobs 6",
            "```",
            "",
            f"---",
            f"",
            f"## ✅ 7. Coverage by Source YAML File ({len(yaml_files)} `KW_*.yaml` files, {total} codes)",
            "",
        ])

    grouped_files: dict[str, list[str]] = defaultdict(list)
    for e in errors:
        grouped_files[e["_source_file"]].append(f"`{e['code']}`")
    for fname in sorted(grouped_files):
        codes_joined = ", ".join(grouped_files[fname])
        lines.append(f"- [`{fname}`](keywords/{fname}): {codes_joined}")

    lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description="Valida e gera docs/pt_BR/Errors.md e docs/en/Errors.md")
    parser.add_argument("--lang", choices=["pt", "en", "all"], default="all", help="Idioma do catálogo a gerar/verificar")
    parser.add_argument("--validate-only", action="store_true", help="Valida apenas YAMLs e paridade sem gravar Markdown")
    parser.add_argument("--verify", action="store_true", help="Verifica se Errors.md está sincronizado em disco (sem gravar)")
    args = parser.parse_args()

    pt_errors, en_errors, problems = validate_all()
    if problems:
        print(f"[ERRO] {len(problems)} problema(s) no catálogo de diagnósticos:", file=sys.stderr)
        for p in problems:
            print(f"  - {p}", file=sys.stderr)
        return 1

    print(f"[OK] Catálogo validado: {len(pt_errors)} códigos PT / {len(en_errors)} códigos EN (100% hint + paridade 1:1).")
    if args.validate_only:
        return 0

    legacy_e, _ = parse_compiler_catalog()
    ebnf_codes = parse_ebnf_diagnostics()

    pt_md = render_markdown("pt", pt_errors, legacy_e, ebnf_codes)
    en_md = render_markdown("en", en_errors, legacy_e, ebnf_codes)

    if args.verify:
        mismatch = False
        if args.lang in ("pt", "all") and (not PT_OUT.exists() or PT_OUT.read_text(encoding="utf-8") != pt_md):
            print(f"[DESINCRONIZADO] {PT_OUT}", file=sys.stderr)
            mismatch = True
        if args.lang in ("en", "all") and (not EN_OUT.exists() or EN_OUT.read_text(encoding="utf-8") != en_md):
            print(f"[DESINCRONIZADO] {EN_OUT}", file=sys.stderr)
            mismatch = True
        return 1 if mismatch else 0

    if args.lang in ("pt", "all"):
        PT_OUT.write_text(pt_md, encoding="utf-8")
        print(f"  [+] Gerado: {PT_OUT}")
    if args.lang in ("en", "all"):
        EN_OUT.write_text(en_md, encoding="utf-8")
        print(f"  [+] Gerado: {EN_OUT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
