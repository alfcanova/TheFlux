"""Infraestrutura compartilhada de status tri-estado, metadados YAML e relatórios de compliance.

Centraliza as constantes `PASS` (`✅`), `FAIL` (`❌`) e `DISABLED` (`🟦` U+1F7E6),
contabilização sobre o denominador de habilitados (`Aprovados / Habilitados`),
seção dedicada de itens não habilitados no relatório sintético, parser de
metadados `.yaml` por exemplo (`os`, `requires_toolchains`, `disabled_targets`) e
classificação de transições em comparações de regressão contra baselines `*00.md`.
"""
from __future__ import annotations

from collections import OrderedDict
from pathlib import Path
import platform
import shutil
from typing import Iterable, Mapping, Sequence

ST_PASS = "PASS"
ST_FAIL = "FAIL"
ST_DISABLED = "DISABLED"

MD_GREEN = "✅"
MD_RED = "❌"
MD_BLUE = "\U0001F7E6"  # 🟦 (Quadrado azul Unicode U+1F7E6)
MD_DISABLED = MD_BLUE
ALL_ICONS: tuple[str, ...] = (MD_GREEN, MD_RED, MD_DISABLED)

# Tuple: (suite_lbl, arquivo, sub_key, sub_label, category, reason)
DisabledEntry = tuple[str, str, str, str, str, str]


def normalize_state(val: str | bool) -> str:
    """Converte booleano legado ou string de estado para `PASS`/`FAIL`/`DISABLED`."""
    if isinstance(val, bool):
        return ST_PASS if val else ST_FAIL
    if val in (ST_PASS, ST_FAIL, ST_DISABLED):
        return val
    return ST_FAIL


def state_icon(val: str | bool) -> str:
    """Retorna o ícone Markdown correspondente ao estado tri-estado."""
    st = normalize_state(val)
    if st == ST_PASS:
        return MD_GREEN
    if st == ST_DISABLED:
        return MD_DISABLED
    return MD_RED


def pair_icon(v1: str | bool, v2: str | bool) -> str:
    """Formata par de ícones lado a lado para células compostas."""
    return f"{state_icon(v1)}{state_icon(v2)}"


def icon_to_state(ch: str) -> str | None:
    if ch == MD_GREEN:
        return ST_PASS
    if ch == MD_RED:
        return ST_FAIL
    if ch == MD_DISABLED:
        return ST_DISABLED
    return None


def extract_cell_states(cell: str) -> list[str]:
    """Extrai a lista ordenada de estados dos ícones presentes em uma célula Markdown."""
    out: list[str] = []
    for ch in cell:
        st = icon_to_state(ch)
        if st is not None:
            out.append(st)
    return out


def cell_to_state(cell: str) -> str | None:
    """Agrega os ícones de uma célula Markdown de tabela de baseline para um estado."""
    states = extract_cell_states(cell)
    if not states:
        return None
    return agg_states(states)


def agg_states(states: Iterable[str | bool]) -> str:
    """Agrega múltiplos sub-estados de uma coluna ou linha: FAIL > PASS > DISABLED."""
    has_pass = False
    seen = False
    for raw in states:
        seen = True
        st = normalize_state(raw)
        if st == ST_FAIL:
            return ST_FAIL
        if st == ST_PASS:
            has_pass = True
    if not seen:
        return ST_FAIL
    return ST_PASS if has_pass else ST_DISABLED


def count_states(states: Iterable[str | bool]) -> tuple[int, int, int, int, int]:
    """Retorna `(aprovados, reprovados, nao_habilitados, habilitados, total)`."""
    ok = 0
    fail = 0
    dis = 0
    for raw in states:
        st = normalize_state(raw)
        if st == ST_PASS:
            ok += 1
        elif st == ST_DISABLED:
            dis += 1
        else:
            fail += 1
    hab = ok + fail
    tot = hab + dis
    return ok, fail, dis, hab, tot


def summary_col_state(ok: int, fail: int, dis: int) -> str:
    """Define o estado visual da linha agregada no relatório sintético (`verde = correto + não habilitado`)."""
    return ST_FAIL if fail > 0 else ST_PASS


def format_rate(ok: int, hab: int, width: int = 7) -> str:
    """Formata a taxa de aprovação sobre um denominador arbitrário."""
    if hab <= 0:
        return "N/A".rjust(width)
    return f"{100.0 * ok / hab:6.2f}%".rjust(width)


def format_green_rate(ok: int, fail: int, dis: int, width: int = 7) -> str:
    """Formata a taxa de verdes (`(aprovados + não habilitados) / total`)."""
    tot = ok + fail + dis
    if tot <= 0:
        return "100.00%".rjust(width)
    return f"{100.0 * (ok + dis) / tot:6.2f}%".rjust(width)


def format_status_notes(fail: int, dis: int, *, md: bool = False) -> str:
    """Formata destaque compacto de reprovados e/ou não habilitados."""
    parts: list[str] = []
    if fail > 0:
        parts.append(f"`{fail}` reprov." if md else f"{fail} reprov.")
    if dis > 0:
        parts.append(f"`{dis}` não hab." if md else f"{dis} não hab.")
    if not parts:
        return ""
    joined = ", ".join(parts)
    return f" — {joined}" if md else f"  [{joined}]"


def classify_transition(prev_state: str, curr_state: str) -> str:
    """Classifica transição entre baseline `00` e execução atual `01`."""
    if prev_state == curr_state:
        return "SAME"
    if prev_state == ST_PASS and curr_state == ST_FAIL:
        return "REGRESSION"
    if prev_state == ST_DISABLED and curr_state == ST_FAIL:
        return "REGRESSION_NEW_ENABLE"
    if prev_state == ST_FAIL and curr_state == ST_PASS:
        return "IMPROVEMENT"
    if prev_state == ST_FAIL and curr_state == ST_DISABLED:
        return "SCOPE_DISABLED_FROM_FAIL"
    if prev_state == ST_PASS and curr_state == ST_DISABLED:
        return "SCOPE_DISABLED"
    if prev_state == ST_DISABLED and curr_state == ST_PASS:
        return "SCOPE_ENABLED"
    return "SAME"


def _infer_disabled_category(reason: str) -> str:
    up = reason.upper()
    for token in ("HOST_ABI_UNSUPPORTED", "OS_UNSUPPORTED", "TOOLCHAIN_MISSING", "TOOL_MISSING", "SKIP_FLAG"):
        if token in up:
            return token
    for code in ("SEM018", "SEM019", "POLY001", "POLY003"):
        if code in up:
            return f"TARGET_UNSUPPORTED ({code})"
    return "TARGET_UNSUPPORTED"


def normalize_target_key(key: str) -> str:
    return key.strip().lower().replace("-", "_")


def expand_target_aliases(target_key: str) -> set[str]:
    """Expande uma chave de sub-check/alvo nos aliases declarativos aceitos pelo `.yaml`."""
    norm = normalize_target_key(target_key)
    aliases = {"all", target_key.strip().lower(), norm}

    if norm in ("lv", "llvm"):
        aliases.update(("llvm", "lv", "native"))
    elif norm in ("in", "vm", "vmr"):
        aliases.add("host")
        if norm in ("vm", "vmr"):
            aliases.add("bytecode")
    elif norm.startswith(("eq_", "run_", "int_", "ext_", "wabt_", "wt_", "wat_", "was_", "wasm_")):
        aliases.add("wasm")
        if norm.startswith(("wat_", "eq_")):
            aliases.add("wat")
        if norm.startswith(("was_", "run_", "int_", "ext_")):
            aliases.add("was")
        if norm.startswith("ext_"):
            aliases.add("ext_wasm")
        if norm.startswith("wabt_"):
            aliases.add("wabt")
        if norm.startswith("wt_"):
            aliases.add("wtools")
        for ver in ("1.0", "2.0", "3.0"):
            vtag = ver.replace(".", "_")
            if norm.endswith(ver) or norm.endswith(vtag):
                aliases.update((f"wasm_{ver}", f"wasm_{vtag}", f"wat_{ver}", f"wat_{vtag}", f"was_{ver}", f"was_{vtag}"))
                break
    return aliases


def host_os_name() -> str:
    sys_name = platform.system().strip().lower()
    if sys_name.startswith("win"):
        return "windows"
    if sys_name.startswith("linux"):
        return "linux"
    if sys_name.startswith("darwin") or "mac" in sys_name:
        return "macos"
    return sys_name or "unknown"


def _normalize_os_token(tok: str) -> str:
    low = tok.strip().lower()
    if low in ("win", "win32", "win64", "windows"):
        return "windows"
    if low in ("linux", "posix"):
        return "linux"
    if low in ("mac", "macos", "darwin"):
        return "macos"
    return low


def _strip_quotes(val: str) -> str:
    s = val.strip()
    if len(s) >= 2 and ((s[0] == '"' and s[-1] == '"') or (s[0] == "'" and s[-1] == "'")):
        return s[1:-1]
    return s


def _strip_inline_comment(line: str) -> str:
    in_s = False
    in_d = False
    for idx, ch in enumerate(line):
        if ch == "'" and not in_d:
            in_s = not in_s
        elif ch == '"' and not in_s:
            in_d = not in_d
        elif ch == "#" and not in_s and not in_d:
            if idx == 0 or line[idx - 1].isspace():
                return line[:idx]
    return line


def _parse_inline_list(val: str) -> list[str]:
    inner = val.strip()[1:-1].strip()
    if not inner:
        return []
    return [_strip_quotes(part) for part in inner.split(",") if _strip_quotes(part)]


def _parse_yaml_simple(text: str) -> dict[str, object]:
    """Parser minimalista stdlib para sidecars `.yaml` quando PyYAML não está instalado."""
    data: dict[str, object] = {}
    cur_key: str | None = None

    for raw in text.splitlines():
        cleaned = _strip_inline_comment(raw).rstrip()
        if not cleaned.strip():
            continue
        indent = len(cleaned) - len(cleaned.lstrip(" "))
        stripped = cleaned.strip()

        if indent == 0 and ":" in stripped and not stripped.startswith("- "):
            k, v = stripped.split(":", 1)
            k = _strip_quotes(k)
            v = v.strip()
            cur_key = None
            if not v:
                cur_key = k
                data[k] = None
            elif v.startswith("[") and v.endswith("]"):
                data[k] = _parse_inline_list(v)
            elif v.lower() in ("true", "yes"):
                data[k] = True
            elif v.lower() in ("false", "no"):
                data[k] = False
            else:
                data[k] = _strip_quotes(v)
            continue

        if cur_key is None:
            continue

        if stripped.startswith("- "):
            item = _strip_quotes(stripped[2:])
            cur_val = data.get(cur_key)
            if cur_val is None:
                cur_val = []
                data[cur_key] = cur_val
            if isinstance(cur_val, list):
                cur_val.append(item)
        elif ":" in stripped:
            sk, sv = stripped.split(":", 1)
            sk = _strip_quotes(sk)
            sv = _strip_quotes(sv)
            cur_val = data.get(cur_key)
            if cur_val is None:
                cur_val = {}
                data[cur_key] = cur_val
            if isinstance(cur_val, dict):
                cur_val[sk] = sv

    return data


def load_example_meta(flux_path: Path | None) -> dict[str, object]:
    """Carrega metadados declarativos `<exemplo>.yaml` (inputs, os, toolchains, disabled_targets)."""
    if flux_path is None:
        return {}
    yaml_path = flux_path.with_suffix(".yaml")
    if not yaml_path.is_file():
        return {}
    try:
        raw_text = yaml_path.read_text(encoding="utf-8-sig", errors="replace")
    except OSError:
        return {}

    parsed: object = None
    try:
        import yaml as _yaml  # type: ignore
    except ImportError:
        _yaml = None

    if _yaml is not None:
        try:
            parsed = _yaml.safe_load(raw_text)
        except Exception:
            parsed = None

    if not isinstance(parsed, dict):
        parsed = _parse_yaml_simple(raw_text)
    return parsed if isinstance(parsed, dict) else {}


def extract_inputs_from_meta(meta: Mapping[str, object]) -> list[str] | None:
    inputs = meta.get("inputs")
    if not isinstance(inputs, list):
        return None
    return [str(v) for v in inputs]


def _is_usable_tool_path(tool_path: str) -> bool:
    if platform.system() == "Windows" and "WindowsApps" in tool_path:
        try:
            # Windows Store aliases (e.g. python3.exe) report 0-byte reparse points or fail to run
            if Path(tool_path).stat().st_size == 0:
                return False
        except OSError:
            return False
    return True


def _find_any_tool(name: str, extra_dirs: Sequence[Path]) -> str | None:
    for alt in (part.strip() for part in name.split("|") if part.strip()):
        p = shutil.which(alt)
        if p and _is_usable_tool_path(p):
            return p
        for d in extra_dirs:
            for cand_name in (f"{alt}.exe", alt):
                c = d / cand_name
                if c.is_file() and _is_usable_tool_path(str(c)):
                    return str(c)
    return None


def check_target_disabled(
    meta: Mapping[str, object],
    target_key: str,
    *,
    extra_bin_dirs: Sequence[Path] = (),
) -> tuple[str, str] | None:
    """Retorna `(categoria, motivo)` caso `target_key` não esteja habilitado pelos metadados `.yaml`."""
    if not meta:
        return None

    disabled_flag = meta.get("disabled")
    if isinstance(disabled_flag, bool) and disabled_flag:
        return ("EXPLICIT_DISABLED", "Exemplo marcado como `disabled: true` no metadado `.yaml`")
    if isinstance(disabled_flag, str) and disabled_flag.strip():
        reason = disabled_flag.strip()
        return (_infer_disabled_category(reason), reason)

    os_spec = meta.get("os")
    allowed_os: list[str] = []
    if isinstance(os_spec, str) and os_spec.strip():
        allowed_os = [_normalize_os_token(os_spec)]
    elif isinstance(os_spec, list):
        allowed_os = [_normalize_os_token(str(x)) for x in os_spec if str(x).strip()]
    if allowed_os:
        cur_os = host_os_name()
        if cur_os not in allowed_os:
            return (
                "OS_UNSUPPORTED",
                f"Requer SO {'/'.join(allowed_os)} (ambiente atual: {cur_os})",
            )

    req_tools_raw = meta.get("requires_toolchains")
    req_tools: list[str] = []
    if isinstance(req_tools_raw, str) and req_tools_raw.strip():
        req_tools = [req_tools_raw.strip()]
    elif isinstance(req_tools_raw, list):
        req_tools = [str(x).strip() for x in req_tools_raw if str(x).strip()]
    if req_tools:
        missing = [t for t in req_tools if _find_any_tool(t, extra_bin_dirs) is None]
        if missing:
            return (
                "TOOLCHAIN_MISSING",
                f"Toolchain(s) ausente(s) no sistema: {', '.join(missing)}",
            )

    dt = meta.get("disabled_targets")
    aliases = expand_target_aliases(target_key)
    if isinstance(dt, dict):
        norm_map = {normalize_target_key(str(k)): str(v).strip() for k, v in dt.items()}
        for cand in (target_key, normalize_target_key(target_key), *sorted(aliases)):
            nc = normalize_target_key(cand)
            if nc in norm_map:
                reason = norm_map[nc] or f"Alvo `{target_key}` desabilitado em metadado `.yaml`"
                return (_infer_disabled_category(reason), reason)
    elif isinstance(dt, list):
        norm_set = {normalize_target_key(str(k)) for k in dt}
        for cand in (target_key, normalize_target_key(target_key), *sorted(aliases)):
            nc = normalize_target_key(cand)
            if nc in norm_set:
                reason = f"Alvo `{target_key}` desabilitado via `disabled_targets` no `.yaml`"
                return (_infer_disabled_category(reason), reason)

    return None


def append_disabled_section_md(
    lines: list[str],
    entries: Sequence[DisabledEntry],
    *,
    heading_level: str = "####",
    subtitle_note: str | None = None,
) -> None:
    """Anexa a seção dedicada de itens `Não Habilitados` dentro do relatório sintético."""
    if not entries:
        lines.append(f"{heading_level} {MD_DISABLED} Não Habilitados / Não Aplicáveis")
        lines.append("")
        lines.append("Nenhuma verificação marcada como não habilitada nesta execução.")
        lines.append("")
        return

    unique_files = {(suite_lbl, fname) for suite_lbl, fname, _, _, _, _ in entries}
    lines.append(
        f"{heading_level} {MD_DISABLED} Não Habilitados / Não Aplicáveis ({len(unique_files)} arquivo(s) / {len(entries)} sub-check(s))"
    )
    lines.append("")
    if subtitle_note:
        lines.append(subtitle_note)
        lines.append("")

    # 1. Tabela agregada por categoria
    cat_files: dict[str, set[tuple[str, str]]] = {}
    cat_checks: dict[str, int] = {}
    cat_sample_reason: dict[str, str] = {}
    for suite_lbl, fname, _sub_k, _sub_lbl, cat, reason in entries:
        cat_files.setdefault(cat, set()).add((suite_lbl, fname))
        cat_checks[cat] = cat_checks.get(cat, 0) + 1
        if cat not in cat_sample_reason and reason:
            cat_sample_reason[cat] = reason

    lines.append("| Categoria | Arquivos | Sub-Checks (`" + MD_DISABLED + "`) | Regra / Motivo |")
    lines.append("| :--- | ---: | ---: | :--- |")
    for cat in sorted(cat_checks.keys(), key=lambda c: (-cat_checks[c], c)):
        n_f = len(cat_files[cat])
        n_c = cat_checks[cat]
        desc = cat_sample_reason.get(cat, "Não aplicável ao alvo/ambiente")
        lines.append(f"| `{cat}` | {n_f} | {n_c} | {desc} |")
    lines.append("")

    # 2. Lista agrupada por (suite, arquivo, categoria, motivo) sem repetição por versão
    grouped: "OrderedDict[tuple[str, str, str, str], list[str]]" = OrderedDict()
    for suite_lbl, fname, sub_k, _sub_lbl, cat, reason in entries:
        gk = (suite_lbl, fname, cat, reason)
        lst = grouped.setdefault(gk, [])
        if sub_k not in lst:
            lst.append(sub_k)

    for idx, ((suite_lbl, fname, cat, reason), sub_keys) in enumerate(grouped.items(), 1):
        cols_str = ", ".join(f"`{sk}`" for sk in sub_keys)
        lines.append(f"{idx}. **[{suite_lbl}] `{fname}`** ({cols_str}): `{cat}` — {reason}")
    lines.append("")


def print_disabled_section_console(entries: Sequence[DisabledEntry]) -> None:
    """Imprime resumo compacto dos itens `Não Habilitados` no terminal."""
    if not entries:
        return
    unique_files = {(suite_lbl, fname) for suite_lbl, fname, _, _, _, _ in entries}
    print(f"\nNÃO HABILITADOS ({len(unique_files)} arquivo(s) / {len(entries)} sub-check(s)):")

    cat_checks: dict[str, int] = {}
    cat_files: dict[str, set[tuple[str, str]]] = {}
    for suite_lbl, fname, _sk, _sl, cat, _reason in entries:
        cat_files.setdefault(cat, set()).add((suite_lbl, fname))
        cat_checks[cat] = cat_checks.get(cat, 0) + 1
    for cat in sorted(cat_checks.keys(), key=lambda c: (-cat_checks[c], c)):
        print(f"  - {MD_DISABLED} {cat:<26}: {len(cat_files[cat])} arquivo(s), {cat_checks[cat]} sub-check(s)")

    grouped: "OrderedDict[tuple[str, str, str, str], list[str]]" = OrderedDict()
    for suite_lbl, fname, sub_k, _sl, cat, reason in entries:
        grouped.setdefault((suite_lbl, fname, cat, reason), []).append(sub_k)
    for (suite_lbl, fname, cat, reason), sub_keys in grouped.items():
        print(f"  * [{suite_lbl}] {fname} [{', '.join(sub_keys)}] {cat}: {reason}")


def print_console_table_header(
    total: int,
    name_w: int,
    col_heads: Sequence[str],
) -> int:
    """Imprime cabeçalho de progresso em console (`progresso | arquivo | ...`) e retorna `w_tot`."""
    w_tot = max(3, len(str(total)))
    prog_col = "progresso".ljust(w_tot * 2 + 3)
    hdr = f"{prog_col} | {'arquivo'.ljust(name_w)} | " + " | ".join(col_heads)
    print(hdr, flush=True)
    print("-" * len(hdr), flush=True)
    return w_tot


def format_console_progress_row(
    done: int,
    total: int,
    w_tot: int,
    name: str,
    name_w: int,
    cells: Sequence[str],
) -> str:
    """Formata linha de progresso `[  1/205] | arquivo | ...` para saída no console."""
    prog = f"[{done:>{w_tot}}/{total:>{w_tot}}]"
    return f"{prog} | {name.ljust(name_w)} | " + " | ".join(cells)
