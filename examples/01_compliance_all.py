"""Validador unificado de conformidade multi-backend 100% interno (TheFlux).

Compara todos os backends internos do compilador self-hosted (`bin/fluxc.exe` e
`bin/fluxwas.exe`, mais `clang` + `libfluxrt` para o alvo nativo LLVM) contra a
saída de referência do interpretador AST (`in`).

Colunas da tabela:
    in | vm+vmr | llvm | wat/was 1.0 | wat/was 2.0 | wat/was 3.0 | result

Semântica das células com 2 ícones (✅✅ / ✅❌ / ❌✅ / ❌❌):
  - `vm+vmr`:
      1º ícone (`vm`) : compilação para bytecode `.fvmbc` (`fluxc --no-run --target vm`)
      2º ícone (`vmr`): execução na VM da linguagem (`fluxc --target vmr`) igual a `in`
  - `wat/was X.0` (`1.0`, `2.0`, `3.0`):
      1º ícone (`eq`) : tradução independente `.flux -> .wat` (`fluxc --target wat-X.0`)
                        + tradução independente `.flux -> .wasm` (`fluxc --target was-X.0`)
                        + conversão interna `.wat -> .wasm` (`fluxwas wat2was -s X.0`)
                        + confirmação byte a byte de que os dois `.wasm` são iguais
      2º ícone (`run`): execução interna do `.wasm` (`fluxwas run -s X.0`) igual a `in`

Uso:
  python examples/01_compliance_all.py --ca --jobs 2
  python examples/01_compliance_all.py --nr --jobs 2
  python examples/01_compliance_all.py --sa --jobs 2
  python examples/01_compliance_all.py --all --jobs 2
  python examples/01_compliance_all.py --ca --filter Arithmetic --no-md
"""
from __future__ import annotations

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import dataclass
from datetime import datetime
import difflib
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8", line_buffering=True)

sys.dont_write_bytecode = True
CALLER_CWD = Path.cwd()

RAIZ = SCRIPT_DIR = Path(__file__).resolve().parent
if (RAIZ / "examples").exists() is False:
    RAIZ = SCRIPT_DIR.parent
EXAMPLES_DIR = RAIZ / "examples"
CANON_DIR = EXAMPLES_DIR / "Canon"
STANDARTS_DIR = EXAMPLES_DIR / "00_Standarts"
BIN_DIR = RAIZ / "bin"
LIB_DIR = RAIZ / "lib"
TMP_BASE = RAIZ / "build" / "intermediates" / "tmp"
DBS_DIR = RAIZ / "dbs"

MD_GREEN = "✅"
MD_RED = "❌"
PAGE_SIZE = 10

_WASMER_DIR = TMP_BASE / "wasmer_dir"
_WASMER_CACHE_DIR = TMP_BASE / "wasmer_cache"
_WASMER_DIR.mkdir(parents=True, exist_ok=True)
_WASMER_CACHE_DIR.mkdir(parents=True, exist_ok=True)

os.environ["FLUX_CI"] = "1"
ENV = dict(
    os.environ,
    PYTHONUTF8="1",
    PYTHONIOENCODING="utf-8",
    PYTHONDONTWRITEBYTECODE="1",
    FLUX_CI="1",
    WASMER_DIR=str(_WASMER_DIR),
    WASMER_CACHE_DIR=str(_WASMER_CACHE_DIR),
)

_SHARED_IO_LOCK = threading.Lock()

STDIN_MAP: dict[str, str] = {
    "ExampleOfInput.flux": "Ana\n30\n9.99\ntrue\nA\n2+3i\n2026-08-28T12:00:00Z\n",
    "ExampleOfUseIoStdLib_IoInputContract.flux": "andre\nluiz\n",
}

EXPECT_ERROR_RE = re.compile(r"^#L\s+EXPECT_ERROR:\s*([A-Z]{2,4}\d{3})", re.MULTILINE)
FNAME_ERROR_RE = re.compile(r"^ExampleOfError_([A-Z]{2,4}\d{3})_")

NR_CHAPTER_TITLES: dict[str, str] = {
    "01_preliminaries": "Capítulo 01: Preliminares, Precisão de Máquina & Análise de Erro (01_preliminaries)",
    "02_linear_algebra": "Capítulo 02: Resolução de Sistemas de Equações Algébricas Lineares (02_linear_algebra)",
    "03_interpolation": "Capítulo 03: Interpolação e Extrapolação (03_interpolation)",
    "04_integration": "Capítulo 04: Integração Numérica de Funções (04_integration)",
    "05_function_evaluation": "Capítulo 05: Avaliação de Funções, Séries e Frações Contínuas (05_function_evaluation)",
    "06_special_functions": "Capítulo 06: Funções Especiais da Física Matemática (06_special_functions)",
    "07_random_numbers": "Capítulo 07: Geração de Números Aleatórios e Métodos de Monte Carlo (07_random_numbers)",
    "08_sorting_selection": "Capítulo 08: Algoritmos de Ordenação e Seleção Estatística (08_sorting_selection)",
    "09_root_finding": "Capítulo 09: Localização de Raízes e Sistemas de Equações Não-Lineares (09_root_finding)",
    "10_minimization": "Capítulo 10: Minimização e Maximização de Funções (10_minimization)",
    "11_eigensystems": "Capítulo 11: Sistemas de Autovalores e Autovetores (11_eigensystems)",
    "12_fast_fourier_transform": "Capítulo 12: Transformada Rápida de Fourier — FFT (12_fast_fourier_transform)",
    "13_fourier_spectral": "Capítulo 13: Aplicações Espectrais e Processamento de Sinais por Fourier (13_fourier_spectral)",
    "14_statistical_description": "Capítulo 14: Descrição Estatística de Dados (14_statistical_description)",
    "15_modeling_data": "Capítulo 15: Modelagem, Ajuste de Parâmetros e Teoria da Estimação (15_modeling_data)",
    "16_classification_inference": "Capítulo 16: Classificação, Agrupamento e Inferência Estatística (16_classification_inference)",
    "17_differential_equations": "Capítulo 17: Integração Numérica de EDOs (17_differential_equations)",
    "18_boundary_value_problems": "Capítulo 18: Problemas de Valor de Contorno em Dois Pontos — BVPs (18_boundary_value_problems)",
    "19_integral_equations": "Capítulo 19: Equações Integrais e Teoria Inversa (19_integral_equations)",
    "20_partial_differential_eqs": "Capítulo 20: Resolução Numérica de EDPs (20_partial_differential_eqs)",
    "21_computational_geometry": "Capítulo 21: Geometria Computacional (21_computational_geometry)",
    "22_less_numerical": "Capítulo 22: Algoritmos Discretos, Criptográficos e Menos Numéricos (22_less_numerical)",
}

SA_CHAPTER_TITLES: dict[str, str] = {
    "01_foundations": "Fundamentos",
    "02_data_structures": "Estruturas de dados",
    "03_graphs": "Grafos",
    "04_strings": "Cadeias de caracteres",
    "05_mathematics": "Matemática",
    "06_numerical_physics": "Física numérica",
    "07_optimization_stat": "Otimização estatística",
    "08_artificial_intel": "Inteligência artificial",
    "09_systems_infra": "Sistemas de equações",
    "10_bio_quantum": "Biologia quantica",
    "11_dsp_multimedia": "Processamento digital de sinais",
    "12_robotics_control": "Robótica de controle",
    "13_classical_crypto": "Crypto classica",
}


def _vendor_tool_dirs(prefix: str, subdir: str = "") -> list[Path]:
    """Retorna diretorios em vendor/ cujo nome inicia com `prefix` (ex.: wasmer-7.6.0/bin)."""
    vendor_dir = RAIZ / "vendor"
    if not vendor_dir.is_dir():
        return []
    dirs: list[Path] = []
    for entry in sorted(vendor_dir.glob(f"{prefix}*")):
        if not entry.is_dir():
            continue
        cand = entry / subdir if subdir else entry
        if cand.is_dir():
            dirs.append(cand)
    return dirs


def _find_tool(name: str, extra_dirs: list[Path], *, prefer_extra: bool = False) -> str | None:
    """Localiza binario executavel no PATH ou em diretorios conhecidos."""
    if prefer_extra:
        for d in extra_dirs:
            for cand_name in (name + ".exe", name):
                c = d / cand_name
                if c.exists():
                    return str(c)
    p = shutil.which(name)
    if p:
        return p
    for d in extra_dirs:
        for cand_name in (name + ".exe", name):
            c = d / cand_name
            if c.exists():
                return str(c)
    return None


def _ler_inputs_manual(yaml_path: Path) -> list[str] | None:
    lines = yaml_path.read_text(encoding="utf-8").splitlines()
    result: list[str] = []
    in_inputs = False
    for ln in lines:
        s = ln.strip()
        if not in_inputs:
            in_inputs = s == "inputs:" or s.startswith("inputs:")
            continue
        if s.startswith("- "):
            item = s[2:].strip()
            if len(item) >= 2 and item[0] == '"' and item[-1] == '"':
                item = item[1:-1]
            result.append(item)
        elif s and not s.startswith("#"):
            break
    return result or None


def ler_inputs_yaml(path: Path) -> list[str] | None:
    yaml_path = path.with_suffix(".yaml")
    if not yaml_path.exists():
        return None
    try:
        import yaml as _yaml
    except ImportError:
        _yaml = None
    try:
        if _yaml is not None:
            data = _yaml.safe_load(yaml_path.read_text(encoding="utf-8"))
            inputs = data.get("inputs") if isinstance(data, dict) else None
        else:
            inputs = _ler_inputs_manual(yaml_path)
    except Exception:
        inputs = None
    if not isinstance(inputs, list):
        return None
    return [str(v) for v in inputs]


def stdin_para(path: Path) -> str:
    inputs = ler_inputs_yaml(path)
    if inputs is not None:
        return "\n".join(inputs) + "\n"
    return STDIN_MAP.get(path.name, "")


def obter_erro_esperado(path: Path) -> str | None:
    if not path.name.startswith("ExampleOfError"):
        return None
    if path.name.startswith("ExampleOfError_RT"):
        return None
    try:
        content = path.read_text(encoding="utf-8", errors="replace")
        m = EXPECT_ERROR_RE.search(content)
        if m:
            code = m.group(1).upper()
            return None if code.startswith("RT") else code
    except Exception:
        pass
    m_fn = FNAME_ERROR_RE.match(path.name)
    if m_fn:
        code = m_fn.group(1).upper()
        return None if code.startswith("RT") else code
    return None


def limpar_scratch_dbs() -> None:
    if not DBS_DIR.exists():
        return
    for entry in DBS_DIR.iterdir():
        if entry.name == ".gitkeep":
            continue
        try:
            if entry.is_dir():
                shutil.rmtree(entry, ignore_errors=True)
            else:
                entry.unlink()
        except Exception:
            pass


def limpar_io_temporarios() -> None:
    for rel in ("io_stdlib_copy.txt", "io_stdlib_moved.txt", "io_stdlib_lines.txt", "io_stdlib_test_dir"):
        target = RAIZ / rel
        if not target.exists():
            continue
        try:
            if target.is_dir():
                shutil.rmtree(target, ignore_errors=True)
            else:
                target.unlink()
        except Exception:
            pass


def garantir_fixture_io() -> None:
    fix = RAIZ / "io_stdlib_fixture.txt"
    if not fix.exists():
        fix.write_text("conteudo fixture io_stdlib\n", encoding="utf-8")


def limpar_t(tmp_dir: Path | None = None) -> None:
    limpar_scratch_dbs()
    limpar_io_temporarios()
    garantir_fixture_io()
    if tmp_dir is not None and tmp_dir.exists():
        shutil.rmtree(tmp_dir, ignore_errors=True)


def _needs_serial(fname: str) -> bool:
    return any(
        tok in fname
        for tok in ("DbStdLib", "IoStdLib", "ArchiveStdLib", "FileSignatureStdLib", "CompressStdLib", "FvmClient")
    )


def _run(
    cmd: list[str],
    *,
    timeout: int = 30,
    input_text: str = "",
    cwd: Path | None = None,
) -> subprocess.CompletedProcess:
    try:
        return subprocess.run(
            cmd,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
            env=ENV,
            input=input_text,
            cwd=str(cwd or RAIZ),
        )
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(cmd, -1, "", "timeout")
    except OSError as exc:
        return subprocess.CompletedProcess(cmd, -1, "", str(exc))


def _one_line(text: str, max_len: int = 90) -> str:
    clean = " ".join(text.replace("\r", "\n").split())
    return clean[:max_len] if len(clean) > max_len else clean


def normalizar_saida(texto: str | None) -> str | None:
    if texto is None:
        return None
    clean = texto.replace("\r\n", "\n").replace("\r", "\n")
    return re.sub(r"(^|[^\w.])(-?0\.0+)(?=[^\w.]|$)", r"\g<1>0", clean)


def diff_em_colunas(nome: str, col: str, ref: str, out: str) -> list[str]:
    rl = ref.splitlines()
    ol = out.splitlines()
    rl_norm = [normalizar_saida(l) for l in rl]
    ol_norm = [normalizar_saida(l) for l in ol]
    sm = difflib.SequenceMatcher(None, rl_norm, ol_norm, autojunk=False)
    rows: list[tuple[int | None, str, str]] = []
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == "equal":
            continue
        n = max(i2 - i1, j2 - j1)
        for k in range(n):
            ri = i1 + k if i1 + k < i2 else None
            oj = j1 + k if j1 + k < j2 else None
            rows.append((ri, rl[ri] if ri is not None else "", ol[oj] if oj is not None else ""))
    if not rows:
        return []
    w1 = max([len(r) for _, r, _ in rows] + [len("in (referencia)")])
    w2 = max([len(o) for _, _, o in rows] + [len(col)])
    out_lines = [f"{nome} [{col}] - valores que divergiram:"]
    out_lines.append(f"  {'linha':>6} | {'in (referencia)'.ljust(w1)} | {col.ljust(w2)}")
    for ri, rv, ov in rows:
        rn = str(ri + 1) if ri is not None else "-"
        out_lines.append(f"  {rn:>6} | {rv.ljust(w1)} | {ov}")
    return out_lines


def _first_diff_preview(ref_norm: str, out_norm: str) -> str:
    rl = ref_norm.splitlines()
    ol = out_norm.splitlines()
    limit = min(len(rl), len(ol))
    for i in range(limit):
        if rl[i] != ol[i]:
            return f"linha {i + 1}: esperado '{_one_line(rl[i], 35)}', obtido '{_one_line(ol[i], 35)}'"
    return f"linhas: esperado {len(rl)}, obtido {len(ol)}"


bc = sys.modules[__name__]
os.chdir(RAIZ)

WAS_VERSIONS: tuple[str, ...] = ("1.0", "2.0", "3.0")

# 10 sub-checks individuais avaliados por arquivo .flux
SUB_CHECKS: tuple[str, ...] = (
    "in",
    "vm",
    "vmr",
    "llvm",
    "eq_1.0",
    "run_1.0",
    "eq_2.0",
    "run_2.0",
    "eq_3.0",
    "run_3.0",
)

SUB_LABELS: dict[str, str] = {
    "in": "IN (referência AST)",
    "vm": "VM (compilação bytecode .fvmbc)",
    "vmr": "VMR (execução VM vs in)",
    "llvm": "LLVM (compilação + execução nativa vs in)",
    "eq_1.0": "WAT/WAS 1.0 [1º ícone: wat + wat2was == was]",
    "run_1.0": "WAT/WAS 1.0 [2º ícone: execução VM 1.0 vs in]",
    "eq_2.0": "WAT/WAS 2.0 [1º ícone: wat + wat2was == was]",
    "run_2.0": "WAT/WAS 2.0 [2º ícone: execução VM 2.0 vs in]",
    "eq_3.0": "WAT/WAS 3.0 [1º ícone: wat + wat2was == was]",
    "run_3.0": "WAT/WAS 3.0 [2º ícone: execução VM 3.0 vs in]",
}

DISPLAY_COLS: tuple[str, ...] = (
    "in",
    "vm+vmr",
    "llvm",
    "wat/was 1.0",
    "wat/was 2.0",
    "wat/was 3.0",
    "result",
)

MD_HEAD: dict[str, str] = {
    "in": "  in   ",
    "vm+vmr": "vm+vmr ",
    "llvm": " llvm  ",
    "wat/was 1.0": "wat/was 1.0 ",
    "wat/was 2.0": "wat/was 2.0",
    "wat/was 3.0": "wat/was 3.0 ",
    "result": "result ",
}

MD_SEP: dict[str, int] = {col: len(MD_HEAD[col]) for col in DISPLAY_COLS}

WASM_SECTION_NAMES: dict[int, str] = {
    0: "Custom",
    1: "Type",
    2: "Import",
    3: "Function",
    4: "Table",
    5: "Memory",
    6: "Global",
    7: "Export",
    8: "Start",
    9: "Element",
    10: "Code",
    11: "Data",
    12: "DataCount",
    13: "Tag",
}


@dataclass(frozen=True)
class SuiteSpec:
    """Metadados de descoberta e formatação de uma suíte de testes."""

    key: str
    title: str
    source_desc: str
    suite_dir: Path
    grouped: bool
    category_titles: dict[str, str]
    fallback_prefix: str
    split_negatives: bool


@dataclass(frozen=True)
class ItemSpec:
    """Arquivo `.flux` individual com posição determinística em ordem alfabética."""

    global_idx: int
    suite_idx: int
    suite_key: str
    cat_key: str
    path: Path
    name: str
    rel_posix: str


@dataclass(frozen=True)
class FailureDetail:
    """Evidência detalhada de falha de compilação, igualdade binária ou execução."""

    name: str
    sub_col: str
    kind: str
    ref: str | None
    detail: str | None


@dataclass
class ItemResult:
    """Resultado completo dos 10 sub-checks de um arquivo `.flux`."""

    item: ItemSpec
    sub_status: dict[str, bool]
    failures: list[FailureDetail]
    elapsed_s: float

    def pair_status(self, k1: str, k2: str) -> tuple[bool, bool]:
        return (self.sub_status.get(k1, False), self.sub_status.get(k2, False))

    def col_ok(self, col: str) -> bool:
        if col == "in":
            return self.sub_status.get("in", False)
        if col == "vm+vmr":
            return self.sub_status.get("vm", False) and self.sub_status.get("vmr", False)
        if col == "llvm":
            return self.sub_status.get("llvm", False)
        if col == "wat/was 1.0":
            return self.sub_status.get("eq_1.0", False) and self.sub_status.get("run_1.0", False)
        if col == "wat/was 2.0":
            return self.sub_status.get("eq_2.0", False) and self.sub_status.get("run_2.0", False)
        if col == "wat/was 3.0":
            return self.sub_status.get("eq_3.0", False) and self.sub_status.get("run_3.0", False)
        if col == "result":
            return self.all_ok
        return False

    @property
    def all_ok(self) -> bool:
        return all(self.sub_status.get(k, False) for k in SUB_CHECKS)


SUITES: dict[str, SuiteSpec] = {
    "ca": SuiteSpec(
        key="ca",
        title="Canon (Linguagem & Standard Library)",
        source_desc="`examples/Canon/`",
        suite_dir=bc.CANON_DIR,
        grouped=False,
        category_titles={},
        fallback_prefix="",
        split_negatives=True,
    ),
    "nr": SuiteSpec(
        key="nr",
        title="Numerical Recipes v3",
        source_desc="`examples/NumericalRecipes/` (22 capítulos clássicos)",
        suite_dir=bc.EXAMPLES_DIR / "NumericalRecipes",
        grouped=True,
        category_titles=NR_CHAPTER_TITLES,
        fallback_prefix="Capítulo",
        split_negatives=False,
    ),
    "sa": SuiteSpec(
        key="sa",
        title="Scientific Algorithms",
        source_desc="`examples/ScientificAlgorithms/` (13 categorias algorítmicas)",
        suite_dir=bc.EXAMPLES_DIR / "ScientificAlgorithms",
        grouped=True,
        category_titles=SA_CHAPTER_TITLES,
        fallback_prefix="Categoria",
        split_negatives=False,
    ),
}


def _resolve_caller_path(raw: str) -> Path:
    p = Path(raw)
    return p if p.is_absolute() else (CALLER_CWD / p).resolve()


def _resolve_internal_tool(cli_arg: str | None, base_name: str) -> str | None:
    """Localiza `fluxc` ou `fluxwas` priorizando argumento explícito e `bin/`."""
    if cli_arg:
        cand = _resolve_caller_path(cli_arg)
        if cand.is_file():
            return str(cand)
        for base in (bc.RAIZ / cli_arg, bc.BIN_DIR / cli_arg):
            if base.is_file():
                return str(base.resolve())
        return shutil.which(cli_arg)

    for cand_name in (f"{base_name}.exe", base_name):
        in_bin = bc.BIN_DIR / cand_name
        if in_bin.is_file():
            return str(in_bin)
    return shutil.which(base_name)


def _suite_md_suffix(suite_keys: list[str], flag_all: bool) -> str:
    if flag_all or len(suite_keys) > 1:
        return "ALL"
    return suite_keys[0].upper()


def _default_md_pair(suite_keys: list[str], flag_all: bool) -> tuple[Path, Path]:
    suf = _suite_md_suffix(suite_keys, flag_all)
    return (
        bc.STANDARTS_DIR / f"compliance_ALL_{suf}00.md",
        bc.STANDARTS_DIR / f"compliance_ALL_{suf}01.md",
    )


def _numbered_md_pair(path: Path) -> tuple[Path, Path]:
    stem = path.stem
    if stem.endswith("00") or stem.endswith("01"):
        stem = stem[:-2]
    suf = path.suffix or ".md"
    return (
        path.with_name(f"{stem}00{suf}"),
        path.with_name(f"{stem}01{suf}"),
    )


def _fmt_rel_display(path: Path) -> str:
    try:
        return str(path.resolve().relative_to(RAIZ.resolve())).replace("\\", "/")
    except ValueError:
        return str(path)


def parse_suite_md_baseline(
    md_path: Path,
    display_cols: tuple[str, ...],
) -> dict[tuple[str, str], dict[str, bool]]:
    """Extrai resultado por (suite_key, arquivo.flux) de um relatorio *00.md."""
    parsed: dict[tuple[str, str], dict[str, bool]] = {}
    if not md_path.is_file():
        return parsed
    try:
        text = md_path.read_text(encoding="utf-8-sig", errors="replace")
    except OSError:
        return parsed

    suite_re = re.compile(r"^##\s+.*?Su[ií]te\s+([A-Z]+):")
    cur_suite = ""
    has_wtools = "wtools 3.0" in display_cols
    legacy_wasmer_cols = tuple(c for c in display_cols if c != "wtools 3.0") if has_wtools else None

    for raw in text.splitlines():
        ln = raw.strip()
        m_suite = suite_re.match(ln)
        if m_suite:
            cur_suite = m_suite.group(1).lower()
            continue
        if not ln.startswith("|") or not cur_suite:
            continue
        parts = [c.strip() for c in ln.strip("|").split("|")]
        if len(parts) < 2 or not parts[0].endswith(".flux"):
            continue
        fname = parts[0]
        cells = parts[1:]
        if len(cells) == len(display_cols):
            cols_for_row = display_cols
        elif legacy_wasmer_cols is not None and len(cells) == len(legacy_wasmer_cols):
            cols_for_row = legacy_wasmer_cols
        else:
            continue
        row_map: dict[str, bool] = {}
        for col, cell in zip(cols_for_row, cells):
            icons = [ch for ch in cell if ch in (MD_GREEN, MD_RED)]
            row_map[col] = bool(icons) and all(ch == MD_GREEN for ch in icons)
        parsed[(cur_suite, fname)] = row_map
    return parsed


def append_suite_regression_md(
    lines: list[str],
    results: list,
    baseline: dict[tuple[str, str], dict[str, bool]],
    base_md: Path,
    out_md: Path,
    display_cols: tuple[str, ...],
) -> tuple[int, int]:
    """Anexa secao de comparacao de regressao entre `out_md` (01) e `base_md` (00)."""
    lines.append("## 📊 Relatório de Regressão vs Baseline Fixa")
    lines.append("")
    lines.append(f"- **Baseline de referência (fixa):** `{_fmt_rel_display(base_md)}`")
    lines.append(f"- **Relatório atual:** `{_fmt_rel_display(out_md)}`")
    lines.append("")

    if not baseline:
        lines.append(
            f"_Baseline `{_fmt_rel_display(base_md)}` não encontrada ou sem linhas válidas; nenhuma comparação executada._"
        )
        lines.append("")
        return 0, 0

    cur_by_key = {(r.item.suite_key, r.item.name): r for r in results}
    common_keys = [k for k in cur_by_key if k in baseline]
    added_keys = [k for k in cur_by_key if k not in baseline]
    removed_keys = [k for k in baseline if k not in cur_by_key]

    lines.append("| Métrica | Baseline 00 | Atual 01 | Delta |")
    lines.append("| :--- | ---: | ---: | ---: |")
    n_base = len(baseline)
    n_cur = len(results)
    for col in display_cols:
        if any(col not in baseline[k] for k in baseline):
            base_ok = sum(1 for v in baseline.values() if v.get(col, False))
            base_tot = sum(1 for v in baseline.values() if col in v)
            cur_ok = sum(1 for r in results if r.col_ok(col))
            if base_tot == 0:
                lines.append(f"| `{col}` | N/A | {cur_ok}/{n_cur} | — |")
                continue
            delta = cur_ok - base_ok
            d_str = f"+{delta}" if delta > 0 else ("=" if delta == 0 else str(delta))
            lines.append(f"| `{col}` | {base_ok}/{base_tot} | {cur_ok}/{n_cur} | {d_str} |")
        else:
            base_ok = sum(1 for v in baseline.values() if v.get(col, False))
            cur_ok = sum(1 for r in results if r.col_ok(col))
            delta = cur_ok - base_ok
            d_str = f"+{delta}" if delta > 0 else ("=" if delta == 0 else str(delta))
            lines.append(f"| `{col}` | {base_ok}/{n_base} | {cur_ok}/{n_cur} | {d_str} |")
    lines.append("")

    reg_items: list[str] = []
    imp_items: list[str] = []
    for key in sorted(common_keys):
        sk, fname = key
        r = cur_by_key[key]
        b = baseline[key]
        reg_cols = [c for c in display_cols if c in b and b[c] and not r.col_ok(c)]
        imp_cols = [c for c in display_cols if c in b and not b[c] and r.col_ok(c)]
        if reg_cols:
            reg_items.append(f"**[{sk.upper()}] `{fname}`**: regrediu em `{', '.join(reg_cols)}`")
        if imp_cols:
            imp_items.append(f"**[{sk.upper()}] `{fname}`**: melhorou em `{', '.join(imp_cols)}`")

    lines.append(f"### ❌ Regressões Detectadas (✅ → ❌): {len(reg_items)}")
    lines.append("")
    if reg_items:
        lines.extend([f"- {it}" for it in reg_items])
    else:
        lines.append(f"Nenhuma regressão detectada em relação à baseline `{_fmt_rel_display(base_md)}`.")
    lines.append("")

    lines.append(f"### ✅ Melhorias Detectadas (❌ → ✅): {len(imp_items)}")
    lines.append("")
    if imp_items:
        lines.extend([f"- {it}" for it in imp_items])
    else:
        lines.append("Nenhuma melhoria pontual em relação à baseline.")
    lines.append("")

    if added_keys or removed_keys:
        lines.append("### 📂 Diferenças de Conjunto de Arquivos vs Baseline")
        lines.append("")
        if added_keys:
            lines.append(f"- **Adicionados ({len(added_keys)}):** {', '.join(f'`{s.upper()}:{n}`' for s, n in added_keys)}")
        if removed_keys:
            lines.append(f"- **Removidos ({len(removed_keys)}):** {', '.join(f'`{s.upper()}:{n}`' for s, n in removed_keys)}")
        lines.append("")

    return len(reg_items), len(imp_items)


def _cat_key_for_path(spec: SuiteSpec, path: Path) -> str:
    if not spec.grouped:
        return ""
    rel = path.resolve().relative_to(spec.suite_dir.resolve())
    return rel.parts[0] if len(rel.parts) > 1 else "geral"


def coletar_itens(
    suite_keys: list[str],
    filter_arg: str | None,
) -> tuple[list[ItemSpec], dict[str, list[ItemSpec]]]:
    """Coleta arquivos `.flux` das suítes selecionadas em ordem alfabética."""
    all_items: list[ItemSpec] = []
    by_suite: dict[str, list[ItemSpec]] = {k: [] for k in suite_keys}
    needle = filter_arg.lower() if filter_arg else None
    global_idx = 0

    for key in suite_keys:
        spec = SUITES[key]
        if not spec.suite_dir.exists():
            print(f"[ERRO] Diretório da suíte não encontrado: {spec.suite_dir}", file=sys.stderr)
            continue

        if spec.grouped:
            raw_files = sorted(
                spec.suite_dir.glob("**/*.flux"),
                key=lambda p: (_cat_key_for_path(spec, p).lower(), p.name.lower()),
            )
        else:
            raw_files = sorted(spec.suite_dir.glob("*.flux"), key=lambda p: p.name.lower())

        suite_root = spec.suite_dir.resolve()
        suite_idx = 0
        for p in raw_files:
            rel_posix = p.resolve().relative_to(suite_root).as_posix()
            if needle and (needle not in p.name.lower() and needle not in rel_posix.lower()):
                continue
            item = ItemSpec(
                global_idx=global_idx,
                suite_idx=suite_idx,
                suite_key=key,
                cat_key=_cat_key_for_path(spec, p),
                path=p,
                name=p.name,
                rel_posix=rel_posix,
            )
            all_items.append(item)
            by_suite[key].append(item)
            global_idx += 1
            suite_idx += 1

    return all_items, by_suite


# ---------------------------------------------------------------------------
# Dissecador de Seções W3C WebAssembly para diagnóstico de igualdade binária
# ---------------------------------------------------------------------------

def _read_uleb128(data: bytes, pos: int) -> tuple[int, int]:
    val = 0
    shift = 0
    n = len(data)
    while pos < n:
        b = data[pos]
        pos += 1
        val |= (b & 0x7F) << shift
        if (b & 0x80) == 0:
            return val, pos
        shift += 7
        if shift > 35:
            break
    raise ValueError("ULEB128 truncado ou inválido")


def _parse_wasm_sections(data: bytes) -> list[tuple[int, str, bytes]]:
    """Extrai lista de `(section_id, label, payload_bytes)` de um binário `.wasm`."""
    if len(data) < 8 or data[:4] != b"\x00asm":
        raise ValueError("Cabeçalho mágico WebAssembly ausente")
    pos = 8
    n = len(data)
    sections: list[tuple[int, str, bytes]] = []
    while pos < n:
        sid = data[pos]
        pos += 1
        sz, pos = _read_uleb128(data, pos)
        if pos + sz > n:
            raise ValueError(f"Seção {sid} truncada (declarado={sz}, restante={n - pos})")
        payload = data[pos : pos + sz]
        pos += sz
        label = WASM_SECTION_NAMES.get(sid, f"Sec{sid}")
        if sid == 0 and payload:
            try:
                nm_len, nm_pos = _read_uleb128(payload, 0)
                if nm_pos + nm_len <= len(payload):
                    cname = payload[nm_pos : nm_pos + nm_len].decode("utf-8", errors="replace")
                    label = f"Custom({cname})"
            except ValueError:
                pass
        sections.append((sid, label, payload))
    return sections


def diagnose_wasm_binary_diff(b_direct: bytes, b_from_wat: bytes) -> tuple[str, str]:
    """Classifica e detalha a divergência entre `.wasm` direto e `.wasm` vindo do `.wat`."""
    try:
        if b_direct[:8] != b_from_wat[:8]:
            return (
                "BIN_DIFF_HEADER",
                f"cabeçalho difere: direto={b_direct[:8].hex()} vs wat2was={b_from_wat[:8].hex()}",
            )
        secs_dir = _parse_wasm_sections(b_direct)
        secs_wat = _parse_wasm_sections(b_from_wat)
    except ValueError as exc:
        return (
            "BIN_DIFF_MALFORMED",
            f"direto={len(b_direct)}B vs wat2was={len(b_from_wat)}B ({exc})",
        )

    norm_dir = [(sid, lbl, pay) for sid, lbl, pay in secs_dir if sid != 0]
    norm_wat = [(sid, lbl, pay) for sid, lbl, pay in secs_wat if sid != 0]
    cust_dir = [(sid, lbl, pay) for sid, lbl, pay in secs_dir if sid == 0]
    cust_wat = [(sid, lbl, pay) for sid, lbl, pay in secs_wat if sid == 0]

    if [(s, p) for s, _, p in norm_dir] == [(s, p) for s, _, p in norm_wat]:
        cd_desc = ", ".join(f"{lbl}={len(p)}B" for _, lbl, p in cust_dir) or "ausente"
        cw_desc = ", ".join(f"{lbl}={len(p)}B" for _, lbl, p in cust_wat) or "ausente"
        norm_ids = ",".join(str(s) for s, _, _ in norm_dir)
        return (
            "BIN_DIFF_CUSTOM_ONLY",
            f"seções normativas [{norm_ids}] 100% idênticas; difere apenas seção Custom "
            f"(direto: {cd_desc} [{len(b_direct)}B] vs wat2was: {cw_desc} [{len(b_from_wat)}B])",
        )

    ids_dir = [s for s, _, _ in norm_dir]
    ids_wat = [s for s, _, _ in norm_wat]
    if ids_dir != ids_wat:
        return (
            "BIN_DIFF_NORMATIVE",
            f"ordem/conjunto de seções normativas difere: direto={ids_dir} vs wat2was={ids_wat}",
        )

    diff_parts: list[str] = []
    for (sid, lbl, p_dir), (_, _, p_wat) in zip(norm_dir, norm_wat):
        if p_dir == p_wat:
            continue
        min_len = min(len(p_dir), len(p_wat))
        first_off = next((i for i in range(min_len) if p_dir[i] != p_wat[i]), min_len)
        n_diff = sum(1 for i in range(min_len) if p_dir[i] != p_wat[i]) + abs(len(p_dir) - len(p_wat))
        w0 = max(0, first_off - 2)
        h_dir = p_dir[w0 : first_off + 4].hex()
        h_wat = p_wat[w0 : first_off + 4].hex()
        diff_parts.append(
            f"sec {sid} ({lbl}): direto={len(p_dir)}B vs wat2was={len(p_wat)}B, "
            f"{n_diff}B divergem, 1º em +{first_off} (direto=0x{h_dir} vs wat2was=0x{h_wat})"
        )

    return ("BIN_DIFF_NORMATIVE", " ; ".join(diff_parts))


# ---------------------------------------------------------------------------
# Avaliação dos 10 sub-checks por arquivo .flux
# ---------------------------------------------------------------------------

def _is_timeout(res: object) -> bool:
    return getattr(res, "returncode", 0) == -1 and getattr(res, "stderr", "") == "timeout"


def _combined_msg(res: object) -> str:
    out = getattr(res, "stdout", "") or ""
    err = getattr(res, "stderr", "") or ""
    return bc._one_line(f"{err} {out}".strip(), 140)


def _match_expected_error(res: object, expected_code: str) -> tuple[bool, str]:
    combined = f"{getattr(res, 'stdout', '') or ''}\n{getattr(res, 'stderr', '') or ''}"
    matched = (getattr(res, "returncode", 0) != 0) and (
        f"[{expected_code} - " in combined or f"[{expected_code}]" in combined
    )
    detail = bc._one_line(combined, 140) or f"rc={getattr(res, 'returncode', 0)}"
    return matched, detail


def _reset_stateful_artifacts(fname: str) -> None:
    if "DbStdLib" in fname:
        bc.limpar_scratch_dbs()
    if "IoStdLib" in fname:
        bc.limpar_io_temporarios()
        bc.garantir_fixture_io()


def _compare_stdout(
    item_name: str,
    sub_col: str,
    out_raw: str,
    ref_raw: str | None,
    ref_norm: str | None,
    failures: list[FailureDetail],
) -> bool:
    if ref_norm is None or ref_raw is None:
        failures.append(FailureDetail(item_name, sub_col, "NO_IN_REF", None, out_raw))
        return False
    out_norm = bc.normalizar_saida(out_raw.rstrip())
    if out_norm != ref_norm:
        failures.append(FailureDetail(item_name, sub_col, "OUT_DIFF", ref_raw, out_raw))
        return False
    return True


def _eval_static_error_all(
    fluxc: str,
    item: ItemSpec,
    expected_code: str,
    stdin_text: str,
    work_dir: Path,
    timeout: int,
) -> tuple[dict[str, bool], list[FailureDetail]]:
    """Valida testes negativos estáticos `#L EXPECT_ERROR:` nos 10 sub-checks."""
    work_dir.mkdir(parents=True, exist_ok=True)
    sub_status: dict[str, bool] = {}
    failures: list[FailureDetail] = []
    exp_msg = f"esperava [{expected_code}]"

    def _check_cmd(sub_key: str, cmd: list[str]) -> bool:
        r = bc._run(cmd, timeout=timeout, input_text=stdin_text, cwd=bc.RAIZ)
        ok, detail = _match_expected_error(r, expected_code)
        sub_status[sub_key] = ok
        if not ok:
            failures.append(FailureDetail(item.name, sub_key, "ERR_MISMATCH", exp_msg, detail))
        return ok

    _check_cmd("in", [fluxc, "--target", "in", str(item.path)])
    _check_cmd("vm", [fluxc, "--no-run", "--target", "vm", "-o", str(work_dir / "e_vm"), str(item.path)])
    _check_cmd("vmr", [fluxc, "--no-run", "--target", "vmr", "-o", str(work_dir / "e_vmr"), str(item.path)])
    _check_cmd("llvm", [fluxc, "--no-run", "--target", "lv", "-o", str(work_dir / "e_lv"), str(item.path)])

    for ver in WAS_VERSIONS:
        vtag = ver.replace(".", "_")
        r_wat = bc._run(
            [fluxc, "--no-run", "--target", f"wat-{ver}", "-o", str(work_dir / f"e_wat_{vtag}"), str(item.path)],
            timeout=timeout,
            input_text=stdin_text,
            cwd=bc.RAIZ,
        )
        r_was = bc._run(
            [fluxc, "--no-run", "--target", f"was-{ver}", "-o", str(work_dir / f"e_was_{vtag}"), str(item.path)],
            timeout=timeout,
            input_text=stdin_text,
            cwd=bc.RAIZ,
        )
        ok_wat, det_wat = _match_expected_error(r_wat, expected_code)
        ok_was, det_was = _match_expected_error(r_was, expected_code)
        ok_eq = ok_wat and ok_was
        sub_status[f"eq_{ver}"] = ok_eq
        if not ok_eq:
            failures.append(
                FailureDetail(
                    item.name,
                    f"eq_{ver}",
                    "ERR_MISMATCH",
                    exp_msg,
                    f"wat-{ver}={'OK' if ok_wat else det_wat} ; was-{ver}={'OK' if ok_was else det_was}",
                )
            )

        _check_cmd(
            f"run_{ver}",
            [fluxc, "--run", "--target", f"was-{ver}", "-o", str(work_dir / f"e_run_{vtag}"), str(item.path)],
        )

    return sub_status, failures


def _eval_positive_all(
    fluxc: str,
    fluxwas: str,
    item: ItemSpec,
    stdin_text: str,
    work_dir: Path,
    timeout: int,
) -> tuple[dict[str, bool], list[FailureDetail]]:
    """Executa todos os 10 sub-checks internos e compara saídas contra `in`."""
    work_dir.mkdir(parents=True, exist_ok=True)
    sub_status: dict[str, bool] = {}
    failures: list[FailureDetail] = []
    stem = item.path.stem

    # 1. Referência: Interpretador AST (`in`)
    _reset_stateful_artifacts(item.name)
    r_in = bc._run([fluxc, "--target", "in", str(item.path)], timeout=timeout, input_text=stdin_text, cwd=bc.RAIZ)
    ok_in = (r_in.returncode == 0) and (r_in.stdout is not None)
    ref_raw = r_in.stdout if ok_in else None
    ref_norm = bc.normalizar_saida(ref_raw.rstrip()) if ok_in and ref_raw is not None else None
    sub_status["in"] = ok_in
    if not ok_in:
        kind_in = "TIMEOUT" if _is_timeout(r_in) else "IN_FAIL"
        failures.append(
            FailureDetail(item.name, "in", kind_in, None, _combined_msg(r_in) or f"rc={r_in.returncode}")
        )

    # 2a. Compilação para Bytecode (`vm`) -> 1º ícone de `vm+vmr`
    vm_base = work_dir / f"{stem}_vm"
    fvmbc_path = Path(str(vm_base) + ".fvmbc")
    r_vm = bc._run(
        [fluxc, "--no-run", "--target", "vm", "-o", str(vm_base), str(item.path)],
        timeout=timeout,
        cwd=bc.RAIZ,
    )
    ok_vm = (r_vm.returncode == 0) and fvmbc_path.is_file() and fvmbc_path.stat().st_size > 0
    sub_status["vm"] = ok_vm
    if not ok_vm:
        kind_vm = "TIMEOUT" if _is_timeout(r_vm) else "COMP_VM_FAIL"
        failures.append(
            FailureDetail(item.name, "vm", kind_vm, ref_raw, _combined_msg(r_vm) or f"rc={r_vm.returncode}")
        )

    # 2b. Execução na VM (`vmr`) -> 2º ícone de `vm+vmr`
    if not fvmbc_path.is_file():
        sub_status["vmr"] = False
        failures.append(FailureDetail(item.name, "vmr", "NO_FVMBC", ref_raw, "artefato .fvmbc não foi gerado na etapa vm"))
    else:
        _reset_stateful_artifacts(item.name)
        r_vmr = bc._run(
            [fluxc, "--target", "vmr", str(fvmbc_path)],
            timeout=timeout,
            input_text=stdin_text,
            cwd=bc.RAIZ,
        )
        if _is_timeout(r_vmr):
            sub_status["vmr"] = False
            failures.append(FailureDetail(item.name, "vmr", "TIMEOUT", ref_raw, "TIMEOUT"))
        elif r_vmr.returncode != 0:
            sub_status["vmr"] = False
            failures.append(
                FailureDetail(item.name, "vmr", "EXEC_VMR_FAIL", ref_raw, _combined_msg(r_vmr) or f"rc={r_vmr.returncode}")
            )
        else:
            sub_status["vmr"] = _compare_stdout(
                item.name, "vmr", r_vmr.stdout or "", ref_raw, ref_norm, failures
            )

    # 3. Compilação e Execução Nativa (`llvm`)
    lv_base = work_dir / f"{stem}_lv"
    exe_path = Path(str(lv_base) + ".exe")
    r_lvc = bc._run(
        [fluxc, "--no-run", "--target", "lv", "-o", str(lv_base), str(item.path)],
        timeout=max(timeout, 60),
        cwd=bc.RAIZ,
    )
    if _is_timeout(r_lvc):
        sub_status["llvm"] = False
        failures.append(FailureDetail(item.name, "llvm", "TIMEOUT", ref_raw, "TIMEOUT na compilação LLVM"))
    elif r_lvc.returncode != 0 or not exe_path.is_file():
        sub_status["llvm"] = False
        failures.append(
            FailureDetail(item.name, "llvm", "COMP_LLVM_FAIL", ref_raw, _combined_msg(r_lvc) or f"rc={r_lvc.returncode}")
        )
    else:
        _reset_stateful_artifacts(item.name)
        r_lvr = bc._run([str(exe_path)], timeout=timeout, input_text=stdin_text, cwd=bc.RAIZ)
        if r_lvr.returncode != 0 and not r_lvr.stdout and not _is_timeout(r_lvr):
            time.sleep(0.25)
            r_lvr = bc._run([str(exe_path)], timeout=timeout, input_text=stdin_text, cwd=bc.RAIZ)
        if _is_timeout(r_lvr):
            sub_status["llvm"] = False
            failures.append(FailureDetail(item.name, "llvm", "TIMEOUT", ref_raw, "TIMEOUT na execução .exe"))
        elif r_lvr.returncode != 0:
            sub_status["llvm"] = False
            failures.append(
                FailureDetail(item.name, "llvm", "EXEC_LLVM_FAIL", ref_raw, _combined_msg(r_lvr) or f"rc={r_lvr.returncode}")
            )
        else:
            sub_status["llvm"] = _compare_stdout(
                item.name, "llvm", r_lvr.stdout or "", ref_raw, ref_norm, failures
            )

    # 4. Pipelines WebAssembly 1.0, 2.0 e 3.0 (`wat/was X.0`: eq_X.0 + run_X.0)
    for ver in WAS_VERSIONS:
        vtag = ver.replace(".", "_")
        eq_key = f"eq_{ver}"
        run_key = f"run_{ver}"

        wat_base = work_dir / f"{stem}_wat_{vtag}"
        wat_path = Path(str(wat_base) + ".wat")
        was_dir_base = work_dir / f"{stem}_was_dir_{vtag}"
        was_dir_path = Path(str(was_dir_base) + ".wasm")
        was_conv_path = work_dir / f"{stem}_was_conv_{vtag}.wasm"

        # 4a. Tradução independente .flux -> .wat
        r_wat = bc._run(
            [fluxc, "--no-run", "--target", f"wat-{ver}", "-o", str(wat_base), str(item.path)],
            timeout=timeout,
            cwd=bc.RAIZ,
        )
        wat_ok = (r_wat.returncode == 0) and wat_path.is_file() and wat_path.stat().st_size > 0

        # 4b. Tradução independente .flux -> .wasm direto
        r_was = bc._run(
            [fluxc, "--no-run", "--target", f"was-{ver}", "-o", str(was_dir_base), str(item.path)],
            timeout=timeout,
            cwd=bc.RAIZ,
        )
        was_dir_ok = (r_was.returncode == 0) and was_dir_path.is_file() and was_dir_path.stat().st_size > 0

        # 4c. Conversão interna .wat -> .wasm via `fluxwas wat2was -s X.0`
        conv_ok = False
        r_conv = None
        if wat_ok:
            r_conv = bc._run(
                [fluxwas, "wat2was", "-s", ver, str(wat_path), "-o", str(was_conv_path)],
                timeout=timeout,
                cwd=bc.RAIZ,
            )
            conv_ok = (r_conv.returncode == 0) and was_conv_path.is_file() and was_conv_path.stat().st_size > 0

        # 4d. Avaliação do 1º ícone (`eq_X.0`): todas as 3 etapas + igualdade byte a byte
        if not wat_ok:
            sub_status[eq_key] = False
            k_wat = "TIMEOUT" if _is_timeout(r_wat) else "COMP_WAT_FAIL"
            failures.append(
                FailureDetail(item.name, eq_key, k_wat, None, _combined_msg(r_wat) or f"rc={r_wat.returncode}")
            )
        elif not conv_ok:
            sub_status[eq_key] = False
            k_conv = "TIMEOUT" if (r_conv is not None and _is_timeout(r_conv)) else "WAT2WAS_FAIL"
            msg_conv = _combined_msg(r_conv) if r_conv is not None else "sem resposta"
            failures.append(FailureDetail(item.name, eq_key, k_conv, None, msg_conv))
        elif not was_dir_ok:
            sub_status[eq_key] = False
            k_was = "TIMEOUT" if _is_timeout(r_was) else "COMP_WAS_FAIL"
            failures.append(
                FailureDetail(item.name, eq_key, k_was, None, _combined_msg(r_was) or f"rc={r_was.returncode}")
            )
        else:
            b_dir = was_dir_path.read_bytes()
            b_conv = was_conv_path.read_bytes()
            if b_dir == b_conv:
                sub_status[eq_key] = True
            else:
                sub_status[eq_key] = False
                diff_kind, diff_desc = diagnose_wasm_binary_diff(b_dir, b_conv)
                h_dir = hashlib.sha256(b_dir).hexdigest()[:12]
                h_conv = hashlib.sha256(b_conv).hexdigest()[:12]
                failures.append(
                    FailureDetail(
                        item.name,
                        eq_key,
                        diff_kind,
                        f"sha256 direto={h_dir} ({len(b_dir)}B)",
                        f"sha256 wat2was={h_conv} ({len(b_conv)}B) — {diff_desc}",
                    )
                )

        # 4e. Avaliação independente do 2º ícone (`run_X.0`): execução interna do .wasm vs `in`
        wasm_to_run = was_dir_path if was_dir_ok else (was_conv_path if conv_ok else None)
        if wasm_to_run is None:
            sub_status[run_key] = False
            failures.append(
                FailureDetail(item.name, run_key, "NO_WASM", ref_raw, f"nenhum binário .wasm {ver} disponível para execução")
            )
        else:
            _reset_stateful_artifacts(item.name)
            r_run = bc._run(
                [fluxwas, "run", "-s", ver, str(wasm_to_run)],
                timeout=timeout,
                input_text=stdin_text,
                cwd=bc.RAIZ,
            )
            if _is_timeout(r_run):
                sub_status[run_key] = False
                failures.append(FailureDetail(item.name, run_key, "TIMEOUT", ref_raw, "TIMEOUT"))
            elif r_run.returncode != 0:
                sub_status[run_key] = False
                failures.append(
                    FailureDetail(item.name, run_key, "EXEC_WAS_FAIL", ref_raw, _combined_msg(r_run) or f"rc={r_run.returncode}")
                )
            else:
                sub_status[run_key] = _compare_stdout(
                    item.name, run_key, r_run.stdout or "", ref_raw, ref_norm, failures
                )

    _reset_stateful_artifacts(item.name)
    return sub_status, failures


def avaliar_item_all(
    fluxc: str,
    fluxwas: str,
    item: ItemSpec,
    run_tmp: Path,
    timeout: int,
) -> ItemResult:
    """Avalia um arquivo `.flux` em diretório isolado com limpeza garantida."""
    t0 = time.monotonic()
    work_dir = run_tmp / f"a_{item.global_idx:05d}"
    stdin_text = bc.stdin_para(item.path)
    expected_code = bc.obter_erro_esperado(item.path)

    def _run_inner() -> tuple[dict[str, bool], list[FailureDetail]]:
        if expected_code:
            return _eval_static_error_all(fluxc, item, expected_code, stdin_text, work_dir, timeout)
        return _eval_positive_all(fluxc, fluxwas, item, stdin_text, work_dir, timeout)

    try:
        if bc._needs_serial(item.name):
            with bc._SHARED_IO_LOCK:
                sub_status, failures = _run_inner()
        else:
            sub_status, failures = _run_inner()
    finally:
        if work_dir.exists():
            shutil.rmtree(work_dir, ignore_errors=True)

    return ItemResult(
        item=item,
        sub_status=sub_status,
        failures=failures,
        elapsed_s=time.monotonic() - t0,
    )


# ---------------------------------------------------------------------------
# Formatação Visual (Console em tempo real + Markdown com relatório sintético)
# ---------------------------------------------------------------------------

def _atomic_write_text(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp_path = path.with_name(f".{path.name}.{os.getpid()}.tmp")
    tmp_path.write_text(text, encoding="utf-8-sig")
    for attempt in range(5):
        try:
            os.replace(tmp_path, path)
            return
        except PermissionError:
            time.sleep(0.02 * (attempt + 1))
    try:
        path.write_text(text, encoding="utf-8")
    finally:
        if tmp_path.exists():
            try:
                tmp_path.unlink()
            except OSError:
                pass


def _icon1(ok: bool) -> str:
    return bc.MD_GREEN if ok else bc.MD_RED


def _icon2(ok1: bool, ok2: bool) -> str:
    return f"{_icon1(ok1)}{_icon1(ok2)}"


def _md_cell(res: ItemResult, col: str) -> str:
    if col == "in":
        return f"  {_icon1(res.sub_status.get('in', False))}   "
    if col == "vm+vmr":
        return f" {_icon2(*res.pair_status('vm', 'vmr'))} "
    if col == "llvm":
        return f"  {_icon1(res.sub_status.get('llvm', False))}   "
    if col == "wat/was 1.0":
        return f"   {_icon2(*res.pair_status('eq_1.0', 'run_1.0'))}    "
    if col == "wat/was 2.0":
        return f"   {_icon2(*res.pair_status('eq_2.0', 'run_2.0'))}    "
    if col == "wat/was 3.0":
        return f"   {_icon2(*res.pair_status('eq_3.0', 'run_3.0'))}    "
    return f"  {_icon1(res.all_ok)}   "


def _md_header(col_width: int) -> list[str]:
    hdr = "| " + "arquivo".ljust(col_width) + " | " + " | ".join(MD_HEAD[c] for c in DISPLAY_COLS) + " |"
    sep = "| " + "-" * col_width + " | " + " | ".join("-" * MD_SEP[c] for c in DISPLAY_COLS) + " |"
    return [hdr, sep]


def _md_row(name: str, res: ItemResult, col_width: int) -> str:
    cells = [name.ljust(col_width), *(_md_cell(res, c) for c in DISPLAY_COLS)]
    return "| " + " | ".join(cells) + " |"


def _append_synthetic_summary_md(lines: list[str], items_res: list[ItemResult], heading: str = "") -> None:
    total = len(items_res)
    if total == 0:
        return
    if heading:
        lines.append(f"### {heading}")
        lines.append("")

    num_w = max(3, len(str(total)))
    lines.append("#### Resumo por Coluna da Tabela")
    lines.append("")
    lines.append("| Coluna | Aprovados | Total | Taxa | Status |")
    lines.append("| :--- | ---: | ---: | ---: | :---: |")
    for col in DISPLAY_COLS:
        ok_cnt = sum(1 for r in items_res if r.col_ok(col))
        pct = (100.0 * ok_cnt / total) if total else 0.0
        ic = _icon1(ok_cnt == total)
        lines.append(f"| `{col}` | {ok_cnt:>{num_w}} | {total:>{num_w}} | {pct:6.2f}% | {ic} |")
    lines.append("")

    # Distribuição dos pares 2-ícones (✅✅ / ✅❌ / ❌✅ / ❌❌)
    pair_specs = [
        ("vm+vmr", "vm", "vmr"),
        ("wat/was 1.0", "eq_1.0", "run_1.0"),
        ("wat/was 2.0", "eq_2.0", "run_2.0"),
        ("wat/was 3.0", "eq_3.0", "run_3.0"),
    ]
    lines.append("#### Distribuição das Colunas Duplas (`✅✅` / `✅❌` / `❌✅` / `❌❌`)")
    lines.append("")
    lines.append("| Coluna Dupla | `✅✅` | `✅❌` | `❌✅` | `❌❌` |")
    lines.append("| :--- | ---: | ---: | ---: | ---: |")
    for lbl, k1, k2 in pair_specs:
        gg = sum(1 for r in items_res if r.pair_status(k1, k2) == (True, True))
        gr = sum(1 for r in items_res if r.pair_status(k1, k2) == (True, False))
        rg = sum(1 for r in items_res if r.pair_status(k1, k2) == (False, True))
        rr = sum(1 for r in items_res if r.pair_status(k1, k2) == (False, False))
        lines.append(f"| `{lbl}` | {gg} | {gr} | {rg} | {rr} |")
    lines.append("")

    lines.append("#### Quebra Granular por Sub-Check (10 verificações por arquivo)")
    lines.append("")
    sub_tot_ok = 0
    sub_tot_all = total * len(SUB_CHECKS)
    for sk in SUB_CHECKS:
        ok_cnt = sum(1 for r in items_res if r.sub_status.get(sk, False))
        sub_tot_ok += ok_cnt
        pct = (100.0 * ok_cnt / total) if total else 0.0
        ic = _icon1(ok_cnt == total)
        lines.append(f"- **{SUB_LABELS[sk]}**: {ic} `{ok_cnt}/{total}` ({pct:.2f}%)")
    all_ic = _icon1(sub_tot_ok == sub_tot_all)
    all_pct = (100.0 * sub_tot_ok / sub_tot_all) if sub_tot_all else 0.0
    lines.append(f"- **TOTAL DE SUB-CHECKS**: {all_ic} `{sub_tot_ok}/{sub_tot_all}` ({all_pct:.2f}%)")
    lines.append("")

    kind_counts = Counter(fd.kind for r in items_res for fd in r.failures)
    if kind_counts:
        lines.append("#### Categorias de Evidências / Falhas Levantadas")
        lines.append("")
        lines.append("| Categoria | Ocorrências |")
        lines.append("| :--- | ---: |")
        for kind, cnt in sorted(kind_counts.items(), key=lambda kv: (-kv[1], kv[0])):
            lines.append(f"| `{kind}` | {cnt} |")
        lines.append("")


def _format_failure_md(idx_f: int, suite_lbl: str, fd: FailureDetail) -> list[str]:
    sub_human = SUB_LABELS.get(fd.sub_col, fd.sub_col)
    if fd.kind == "IN_FAIL":
        return [f"{idx_f}. **[{suite_lbl}] `{fd.name}`** (`{sub_human}`): `IN_FAIL` — `{fd.detail}`"]
    if fd.kind == "NO_IN_REF":
        return [f"{idx_f}. **[{suite_lbl}] `{fd.name}`** (`{sub_human}`): `NO_IN_REF` — referência `in` falhou"]
    if fd.kind == "ERR_MISMATCH":
        return [
            f"{idx_f}. **[{suite_lbl}] `{fd.name}`** (`{sub_human}`): `ERR_MISMATCH` — {fd.ref}, obtido `{fd.detail}`"
        ]
    if fd.kind.startswith("BIN_DIFF_"):
        return [
            f"{idx_f}. **[{suite_lbl}] `{fd.name}`** (`{sub_human}`): `{fd.kind}` — {fd.ref} vs {fd.detail}"
        ]
    if fd.kind == "OUT_DIFF" and fd.ref is not None and fd.detail is not None:
        ref_n = bc.normalizar_saida(fd.ref.rstrip()) or ""
        out_n = bc.normalizar_saida(fd.detail.rstrip()) or ""
        preview = bc._first_diff_preview(ref_n, out_n)
        out = [f"{idx_f}. **[{suite_lbl}] `{fd.name}`** (`{sub_human}`): `OUT_DIFF` — diverge de `in` ({preview})"]
        diff_lines = bc.diff_em_colunas(fd.name, fd.sub_col, fd.ref, fd.detail)
        if diff_lines:
            out.append("   ```text")
            for dl in diff_lines[:25]:
                out.append(f"   {dl}")
            if len(diff_lines) > 25:
                out.append(f"   ... (+{len(diff_lines) - 25} linhas de diff)")
            out.append("   ```")
        return out
    return [f"{idx_f}. **[{suite_lbl}] `{fd.name}`** (`{sub_human}`): `{fd.kind}` — `{fd.detail or 'sem saída'}`"]


def render_markdown(
    suite_keys: list[str],
    by_suite_items: dict[str, list[ItemSpec]],
    committed_by_idx: dict[int, ItemResult],
    total_count: int,
    fluxc_path: str,
    fluxwas_path: str,
    started_at: str,
    finished: bool,
    baseline: dict[tuple[str, str], dict[str, bool]] | None = None,
    base_md: Path | None = None,
    out_md: Path | None = None,
) -> str:
    """Constrói o relatório Markdown completo (em tempo real e consolidado final)."""
    done_count = len(committed_by_idx)
    status_lbl = (
        f"Concluído ({done_count}/{total_count} arquivos)"
        if finished
        else f"Em execução em tempo real ({done_count}/{total_count} arquivos processados)"
    )
    suites_str = ", ".join(SUITES[k].source_desc for k in suite_keys)
    lines: list[str] = [
        "# 📊 Tabela Unificada de Conformidade Interna TheFlux (`compliance_all.py`)",
        "",
        f"> **Status**: {status_lbl} | **Atualizado em**: `{datetime.now().strftime('%Y-%m-%d %H:%M:%S')}` (início `{started_at}`)",
        f"> **Suítes**: {suites_str}",
        f"> **Compilador**: `{fluxc_path}` | **Toolchain Wasm Interna**: `{fluxwas_path}`",
        "> **Colunas**: `in` (referência AST) | `vm+vmr` (1º bytecode `.fvmbc`, 2º execução VM) | `llvm` (nativo `.exe`) | `wat/was 1.0`, `2.0`, `3.0` (1º `flux->wat` + `fluxwas wat2was` == `flux->was` direto; 2º execução `fluxwas run` == `in`) | `result` (`✅` se 10/10 verdes)",
        "",
    ]

    all_committed: list[ItemResult] = []
    for key in suite_keys:
        spec = SUITES[key]
        suite_items = by_suite_items.get(key, [])
        suite_res = [committed_by_idx[it.global_idx] for it in suite_items if it.global_idx in committed_by_idx]
        all_committed.extend(suite_res)

        lines.append(f"## 📦 Suíte {key.upper()}: {spec.title} ({len(suite_res)}/{len(suite_items)})")
        lines.append("")
        if not suite_items:
            lines.append("_Nenhum arquivo selecionado nesta suíte._")
            lines.append("")
            continue
        if not suite_res:
            lines.append("_Aguardando conclusão dos primeiros arquivos..._")
            lines.append("")
            continue

        col_w = max([67 if not spec.grouped else 77] + [len(r.item.name) for r in suite_res])
        if spec.split_negatives:
            pos_res = [r for r in suite_res if not r.item.name.startswith("ExampleOfError")]
            err_res = [r for r in suite_res if r.item.name.startswith("ExampleOfError")]
            if pos_res:
                lines.append("### Programas Regulares de Execução")
                lines.append("")
                for start in range(0, len(pos_res), bc.PAGE_SIZE):
                    chunk = pos_res[start : start + bc.PAGE_SIZE]
                    lines.append(f"#### Tabela de conformidade — página {start // bc.PAGE_SIZE + 1}")
                    lines.append("")
                    lines.extend(_md_header(col_w))
                    for r in chunk:
                        lines.append(_md_row(r.item.name, r, col_w))
                    lines.append("")
            if err_res:
                lines.append("### 🧪 Tabela de Conformidade — Testes de Diagnósticos e Erros (Negativos)")
                lines.append("")
                lines.extend(_md_header(col_w))
                for r in err_res:
                    lines.append(_md_row(r.item.name, r, col_w))
                lines.append("")
        else:
            grouped_rows: dict[str, list[ItemResult]] = {}
            for r in suite_res:
                grouped_rows.setdefault(r.item.cat_key, []).append(r)
            for cat_key in sorted(grouped_rows.keys(), key=str.lower):
                titulo = spec.category_titles.get(cat_key, f"{spec.fallback_prefix} {cat_key}")
                lines.append(f"### Tabela de conformidade — {titulo}")
                lines.append("")
                lines.extend(_md_header(col_w))
                for r in grouped_rows[cat_key]:
                    lines.append(_md_row(r.item.name, r, col_w))
                lines.append("")

        if len(suite_keys) > 1:
            _append_synthetic_summary_md(lines, suite_res, heading=f"Relatório Sintético — {spec.title}")

    lines.append("## 📈 Relatório Sintético Consolidado")
    lines.append("")
    if all_committed:
        _append_synthetic_summary_md(lines, all_committed)
    else:
        lines.append("_Nenhum arquivo concluído ainda._")
        lines.append("")

    if finished and all_committed and base_md is not None and out_md is not None:
        append_suite_regression_md(lines, all_committed, baseline or {}, base_md, out_md, DISPLAY_COLS)

    all_failures: list[tuple[str, FailureDetail]] = [
        (r.item.suite_key.upper(), fd) for r in all_committed for fd in r.failures
    ]
    lines.append(f"## 🔍 Detalhamento de Erros e Evidências ({len(all_failures)} ocorrência(s))")
    lines.append("")
    if not all_failures:
        lines.append("Nenhuma falha ou divergência detectada em nenhum dos 10 sub-checks.")
        lines.append("")
    else:
        for idx_f, (sk, fd) in enumerate(all_failures, 1):
            lines.extend(_format_failure_md(idx_f, sk, fd))
        lines.append("")

    return "\n".join(lines).rstrip() + "\n"


def _imprimir_cabecalho_suite(spec: SuiteSpec, items: list[ItemSpec]) -> tuple[int, int]:
    total = len(items)
    base_w = 67 if not spec.grouped else 77
    name_w = max([base_w] + [len(it.name) for it in items])
    w_tot = max(3, len(str(total)))
    print(f"\n[*] Suíte {spec.key.upper()}: {spec.title} ({total} arquivo(s))", flush=True)
    for ln in _md_header(name_w):
        print(ln, flush=True)
    return name_w, w_tot


def _imprimir_linha_console(
    suite_done: int,
    suite_total: int,
    res: ItemResult,
    name_w: int,
    w_tot: int,
) -> None:
    _ = (suite_done, suite_total, w_tot)
    print(_md_row(res.item.name, res, name_w), flush=True)


def _imprimir_resumo_final_console(
    results: list[ItemResult],
    md_path: Path | None,
    base_md: Path | None = None,
) -> None:
    print()
    print("=" * 86)
    print("RELATÓRIO SINTÉTICO — COMPLIANCE ALL (100% TOOLCHAIN INTERNA THEFLUX)")
    print("=" * 86)
    total = len(results)
    if total == 0:
        print("Nenhum arquivo executado.")
        return

    print("1) Resumo por Coluna:")
    for col in DISPLAY_COLS:
        ok_cnt = sum(1 for r in results if r.col_ok(col))
        pct = 100.0 * ok_cnt / total
        ic = _icon1(ok_cnt == total)
        print(f"   {col:<13}: {ic} {ok_cnt:>4}/{total:<4} ({pct:6.2f}%)")

    print("\n2) Distribuição das Colunas com 2 Ícones (✅✅ / ✅❌ / ❌✅ / ❌❌):")
    for lbl, k1, k2 in (
        ("vm+vmr", "vm", "vmr"),
        ("wat/was 1.0", "eq_1.0", "run_1.0"),
        ("wat/was 2.0", "eq_2.0", "run_2.0"),
        ("wat/was 3.0", "eq_3.0", "run_3.0"),
    ):
        gg = sum(1 for r in results if r.pair_status(k1, k2) == (True, True))
        gr = sum(1 for r in results if r.pair_status(k1, k2) == (True, False))
        rg = sum(1 for r in results if r.pair_status(k1, k2) == (False, True))
        rr = sum(1 for r in results if r.pair_status(k1, k2) == (False, False))
        print(f"   {lbl:<13}: ✅✅={gg:<4}  ✅❌={gr:<4}  ❌✅={rg:<4}  ❌❌={rr:<4}")

    print("\n3) Quebra Granular dos 10 Sub-Checks:")
    for sk in SUB_CHECKS:
        ok_cnt = sum(1 for r in results if r.sub_status.get(sk, False))
        pct = 100.0 * ok_cnt / total
        ic = _icon1(ok_cnt == total)
        print(f"   {SUB_LABELS[sk]:<46}: {ic} {ok_cnt:>4}/{total:<4} ({pct:6.2f}%)")

    kind_counts = Counter(fd.kind for r in results for fd in r.failures)
    if kind_counts:
        print("\n4) Categorias de Evidências Levantadas:")
        for kind, cnt in sorted(kind_counts.items(), key=lambda kv: (-kv[1], kv[0])):
            print(f"   {kind:<24}: {cnt}")

    print("-" * 86)
    if md_path is not None:
        print(f"Relatório gravado (Atual 01) : {md_path}")
    if base_md is not None:
        print(f"Baseline fixa     (Ref   00) : {base_md}")

    all_failures = [fd for r in results for fd in r.failures]
    if all_failures:
        print(f"\nERROS DETALHADOS ({len(all_failures)} ocorrência(s)):")
        for fd in all_failures:
            if fd.kind == "OUT_DIFF" and fd.ref is not None and fd.detail is not None:
                print(f"  - {fd.name} [{fd.sub_col}] OUT_DIFF:")
                for ln in bc.diff_em_colunas(fd.name, fd.sub_col, fd.ref, fd.detail):
                    print(f"    {ln}")
            elif fd.kind.startswith("BIN_DIFF_"):
                print(f"  - {fd.name} [{fd.sub_col}] {fd.kind}: {fd.ref} vs {fd.detail}")
            elif fd.kind == "ERR_MISMATCH":
                print(f"  - {fd.name} [{fd.sub_col}] ERR_MISMATCH: {fd.ref}, obtido: {fd.detail}")
            else:
                print(f"  - {fd.name} [{fd.sub_col}] {fd.kind}: {fd.detail or 'sem saída'}")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description=(
            "Validador unificado 100% interno (in | vm+vmr | llvm | wat/was 1.0 | "
            "wat/was 2.0 | wat/was 3.0 | result)."
        )
    )
    parser.add_argument("--ca", action="store_true", help="Executa examples/Canon")
    parser.add_argument("--nr", action="store_true", help="Executa examples/NumericalRecipes")
    parser.add_argument("--sa", action="store_true", help="Executa examples/ScientificAlgorithms")
    parser.add_argument(
        "--all",
        action="store_true",
        help="Executa todas as suítes (--ca, --nr e --sa) gravando em compliance_ALL_ALL.md",
    )
    parser.add_argument("--filter", "-f", type=str, default=None, help="Filtra arquivos por substring (case-insensitive)")
    parser.add_argument(
        "--jobs",
        "-j",
        type=int,
        default=2,
        help="Número de workers paralelos (padrão: 2)",
    )
    parser.add_argument("--timeout", type=int, default=300, help="Timeout em segundos por subprocesso (padrão: 300)")
    parser.add_argument("--fluxc", type=str, default=None, help="Caminho alternativo para bin/fluxc.exe")
    parser.add_argument("--fluxwas", type=str, default=None, help="Caminho alternativo para bin/fluxwas.exe")
    parser.add_argument(
        "--out-md",
        type=str,
        default=None,
        help="Caminho customizado do Markdown de saída (padrão automático: compliance_ALL_{CA,NR,SA,ALL}.md)",
    )
    parser.add_argument("--no-md", action="store_true", help="Não grava relatório Markdown em disco")
    return parser


def main() -> int:
    parser = build_parser()
    args = parser.parse_args()

    if not (args.ca or args.nr or args.sa or args.all):
        parser.error("Informe ao menos uma flag de suíte: --ca, --nr, --sa ou --all.")

    suite_keys = ["ca", "nr", "sa"] if args.all else [k for k in ("ca", "nr", "sa") if getattr(args, k)]

    fluxc = _resolve_internal_tool(args.fluxc, "fluxc")
    if not fluxc:
        print("[ERRO] Executável interno 'fluxc' não encontrado em bin/ ou PATH.", file=sys.stderr)
        return 1

    fluxwas = _resolve_internal_tool(args.fluxwas, "fluxwas")
    if not fluxwas:
        print("[ERRO] Executável interno 'fluxwas' não encontrado em bin/ ou PATH.", file=sys.stderr)
        return 1

    default_base_md, default_out_md = _default_md_pair(suite_keys, args.all)
    if args.no_md:
        base_md: Path | None = None
        out_md: Path | None = None
    elif args.out_md:
        base_md, out_md = _numbered_md_pair(_resolve_caller_path(args.out_md))
    elif args.filter:
        base_md = None
        out_md = None
        print(
            f"[*] Modo --filter ativo: '{default_out_md}' preservado sem alterações (use --out-md para salvar filtro).",
            flush=True,
        )
    else:
        base_md = default_base_md
        out_md = default_out_md

    baseline = parse_suite_md_baseline(base_md, DISPLAY_COLS) if (base_md is not None and out_md is not None) else {}

    jobs = max(1, args.jobs)
    timeout = max(1, args.timeout)

    all_items, by_suite_items = coletar_itens(suite_keys, args.filter)
    total_count = len(all_items)
    if total_count == 0:
        print("[AVISO] Nenhum arquivo .flux encontrado para os critérios selecionados.")
        return 1 if args.filter else 0

    started_at = datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    bc.TMP_BASE.mkdir(parents=True, exist_ok=True)
    run_tmp = Path(tempfile.mkdtemp(prefix="cmp_all_", dir=str(bc.TMP_BASE)))
    bc.garantir_fixture_io()

    suite_headers = {k: (0, 0) for k in suite_keys}
    suite_done_counts = {k: 0 for k in suite_keys}
    pending_by_idx: dict[int, ItemResult] = {}
    committed_by_idx: dict[int, ItemResult] = {}
    commit_cursor = 0
    active_suite_key: str | None = None
    state_lock = threading.Lock()

    if out_md is not None:
        _atomic_write_text(
            out_md,
            render_markdown(
                suite_keys, by_suite_items, committed_by_idx, total_count, fluxc, fluxwas, started_at, finished=False
            ),
        )

    def _commit_ready_locked() -> None:
        nonlocal commit_cursor, active_suite_key
        advanced = False
        while commit_cursor in pending_by_idx:
            res = pending_by_idx.pop(commit_cursor)
            sk = res.item.suite_key
            if sk != active_suite_key:
                active_suite_key = sk
                suite_headers[sk] = _imprimir_cabecalho_suite(SUITES[sk], by_suite_items[sk])
            suite_done_counts[sk] += 1
            name_w, w_tot = suite_headers[sk]
            _imprimir_linha_console(suite_done_counts[sk], len(by_suite_items[sk]), res, name_w, w_tot)
            committed_by_idx[commit_cursor] = res
            commit_cursor += 1
            advanced = True

        if advanced and out_md is not None:
            _atomic_write_text(
                out_md,
                render_markdown(
                    suite_keys,
                    by_suite_items,
                    committed_by_idx,
                    total_count,
                    fluxc,
                    fluxwas,
                    started_at,
                    finished=False,
                ),
            )

    print(f"[*] Compilador interno : {fluxc}", flush=True)
    print(f"[*] Toolchain Wasm int.: {fluxwas}", flush=True)
    print(
        f"[*] Suítes: {', '.join(suite_keys)} | Total: {total_count} arquivo(s) | Workers: {jobs} | Timeout: {timeout}s",
        flush=True,
    )

    interrupted = False
    try:
        if jobs <= 1 or total_count <= 1:
            for item in all_items:
                res = avaliar_item_all(fluxc, fluxwas, item, run_tmp, timeout)
                with state_lock:
                    pending_by_idx[item.global_idx] = res
                    _commit_ready_locked()
        else:
            with ThreadPoolExecutor(max_workers=jobs) as pool:
                futs = {
                    pool.submit(avaliar_item_all, fluxc, fluxwas, item, run_tmp, timeout): item for item in all_items
                }
                for fut in as_completed(futs):
                    res = fut.result()
                    with state_lock:
                        pending_by_idx[res.item.global_idx] = res
                        _commit_ready_locked()
    except KeyboardInterrupt:
        interrupted = True
        print("\n[!] Execução interrompida pelo usuário; salvando progresso parcial...", flush=True)
    finally:
        bc.limpar_t(run_tmp)
        if out_md is not None:
            _atomic_write_text(
                out_md,
                render_markdown(
                    suite_keys,
                    by_suite_items,
                    committed_by_idx,
                    total_count,
                    fluxc,
                    fluxwas,
                    started_at,
                    finished=not interrupted,
                    baseline=baseline,
                    base_md=base_md,
                    out_md=out_md,
                ),
            )

    ordered_results = [committed_by_idx[i] for i in sorted(committed_by_idx.keys())]
    _imprimir_resumo_final_console(ordered_results, out_md, base_md)
    if interrupted:
        return 130
    return 0 if all(r.all_ok for r in ordered_results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
