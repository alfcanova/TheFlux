"""Validador oficial W3C WebAssembly (.wast) 100% interno (TheFlux).

Executa as suítes normativas oficiais da W3C presentes em:
  - `vendor/wa-1.0/test` (`--wa1` -> `examples/00_Standarts/compliance_wast_WA101.md` vs `...WA100.md`)
  - `vendor/wa-2.0/test` (`--wa2` -> `examples/00_Standarts/compliance_wast_WA201.md` vs `...WA200.md`)
  - `vendor/wa-3.0/test` (`--wa3` -> `examples/00_Standarts/compliance_wast_WA301.md` vs `...WA300.md`)
  - todas as três        (`--all` -> `examples/00_Standarts/compliance_wast_ALL01.md` vs `...ALL00.md`)

Toda a montagem `.wat`, codificação/decodificação `.wasm`, roundtrip `was2wat -> wat2was`,
validação formal W3C, linkagem (`spectest` + `register`) e execução das asserções é
realizada 100% internamente por `bin/fluxwast.exe` (`Was1`, `Was2` e `Was3` em FDSL).

Colunas da tabela (sem coluna "detalhe"; erros detalhados ao final do arquivo):
    arquivo | mod+rt | mal | inv | lnk | exec | asserts | result

Uso:
  python examples/00_compliance_wast.py --wa1 --jobs 2
  python examples/00_compliance_wast.py --wa2 --jobs 2
  python examples/00_compliance_wast.py --wa3 --jobs 2
  python examples/00_compliance_wast.py --all --jobs 2
  python examples/00_compliance_wast.py --wa1 --filter i32 --no-md
"""
from __future__ import annotations

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor, as_completed
import ctypes
from ctypes import wintypes
from dataclasses import dataclass, field
from datetime import datetime
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import threading
import time

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8", line_buffering=True)

sys.dont_write_bytecode = True
CALLER_CWD = Path.cwd()

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

import compliance_common as cc

RAIZ = SCRIPT_DIR.parent.resolve()
BIN_DIR = RAIZ / "bin"
VENDOR_DIR = RAIZ / "vendor"
STANDARTS_DIR = SCRIPT_DIR / "00_Standarts"

os.chdir(RAIZ)

MD_GREEN = cc.MD_GREEN
MD_RED = cc.MD_RED
MD_DISABLED = cc.MD_DISABLED
PAGE_SIZE = 50
FILE_COL_WIDTH = 52

# Limite rígido de memória por subprocesso fluxwast.exe no Windows (4.0 GiB)
# para impedir explosão de RAM caso algum teste W3C (ex.: table_grow / memory_grow)
# acione alocação não limitada na VM.
MAX_CHILD_MEM_BYTES = 4096 * 1024 * 1024

SUB_CHECKS: tuple[str, ...] = ("mod", "rt", "mal", "inv", "lnk", "exec")

SUB_LABELS: dict[str, str] = {
    "mod": "MOD (parse/decode + validação W3C + instanciação dos módulos positivos)",
    "rt": "RT  (roundtrip normativo was2wat -> wat2was dos módulos positivos)",
    "mal": "MAL (rejeição léxica/binária de assert_malformed)",
    "inv": "INV (rejeição estática de tipos em assert_invalid)",
    "lnk": "LNK (register + spectest + rejeição de assert_unlinkable)",
    "exec": "EXEC (invoke/get + assert_return/nan/trap/exception/exhaustion)",
}

DISPLAY_COLS: tuple[str, ...] = (
    "mod+rt",
    "mal",
    "inv",
    "lnk",
    "exec",
    "asserts",
    "result",
)

MD_HEAD: dict[str, str] = {
    "mod+rt": " mod+rt ",
    "mal": "  mal  ",
    "inv": " inv  ",
    "lnk": "  lnk  ",
    "exec": "  exec ",
    "asserts": "   asserts   ",
    "result": "result ",
}

MD_SEP: dict[str, int] = {col: len(MD_HEAD[col]) for col in DISPLAY_COLS}


@dataclass(frozen=True)
class SuiteSpec:
    """Especificação de uma suíte oficial W3C em `vendor/wa-X.0/test`."""

    key: str
    was_ver: str
    md_suffix: str
    title: str
    source_desc: str
    test_dir: Path
    grouped: bool


@dataclass(frozen=True)
class WastItem:
    """Arquivo `.wast` individual descoberto em ordem determinística."""

    global_idx: int
    suite_idx: int
    suite_key: str
    was_ver: str
    cat_key: str
    path: Path
    display_name: str
    rel_posix: str


@dataclass(frozen=True)
class WastError:
    """Evidência individual reportada por `fluxwast` ou pelo supervisor de processo."""

    display_name: str
    cat: str
    line_no: int
    msg: str


@dataclass
class WastResult:
    """Contadores normativos e erros detalhados de um arquivo `.wast`."""

    item: WastItem
    proc_ok: bool
    mod_ok: int
    mod_tot: int
    rt_ok: int
    rt_tot: int
    mal_ok: int
    mal_tot: int
    inv_ok: int
    inv_tot: int
    lnk_ok: int
    lnk_tot: int
    exec_ok: int
    exec_tot: int
    errors: list[WastError]
    elapsed_s: float
    no_roundtrip: bool = False
    disabled_reasons: dict[str, tuple[str, str]] = field(default_factory=dict)

    @property
    def asserts_ok(self) -> int:
        return self.mod_ok + self.mal_ok + self.inv_ok + self.lnk_ok + self.exec_ok

    @property
    def asserts_tot(self) -> int:
        return self.mod_tot + self.mal_tot + self.inv_tot + self.lnk_tot + self.exec_tot

    def sub_state(self, sk: str) -> str:
        if sk in self.disabled_reasons:
            return cc.ST_DISABLED
        if sk == "rt" and self.no_roundtrip:
            return cc.ST_DISABLED
        if not self.proc_ok:
            return cc.ST_FAIL
        if sk == "mod":
            return cc.ST_PASS if self.mod_ok == self.mod_tot else cc.ST_FAIL
        if sk == "rt":
            return cc.ST_PASS if self.rt_ok == self.rt_tot else cc.ST_FAIL
        if sk == "mal":
            return cc.ST_PASS if self.mal_ok == self.mal_tot else cc.ST_FAIL
        if sk == "inv":
            return cc.ST_PASS if self.inv_ok == self.inv_tot else cc.ST_FAIL
        if sk == "lnk":
            return cc.ST_PASS if self.lnk_ok == self.lnk_tot else cc.ST_FAIL
        if sk == "exec":
            return cc.ST_PASS if self.exec_ok == self.exec_tot else cc.ST_FAIL
        return cc.ST_FAIL

    def sub_ok(self, sk: str) -> bool:
        return self.sub_state(sk) == cc.ST_PASS

    def pair_mod_rt(self) -> tuple[str, str]:
        return (self.sub_state("mod"), self.sub_state("rt"))

    def col_state(self, col: str) -> str:
        if col == "mod+rt":
            return cc.agg_states((self.sub_state("mod"), self.sub_state("rt")))
        if col in ("mal", "inv", "lnk", "exec"):
            return self.sub_state(col)
        if col == "asserts":
            if not self.proc_ok:
                return cc.ST_FAIL
            if all(self.sub_state(sk) == cc.ST_DISABLED for sk in SUB_CHECKS):
                return cc.ST_DISABLED
            return cc.ST_PASS if self.asserts_ok == self.asserts_tot else cc.ST_FAIL
        if col == "result":
            return self.result_state
        return cc.ST_FAIL

    def col_ok(self, col: str) -> bool:
        return self.col_state(col) == cc.ST_PASS

    @property
    def result_state(self) -> str:
        if not self.proc_ok:
            return cc.ST_FAIL
        return cc.agg_states(self.sub_state(sk) for sk in SUB_CHECKS)

    @property
    def has_failures(self) -> bool:
        return (not self.proc_ok) or any(self.sub_state(sk) == cc.ST_FAIL for sk in SUB_CHECKS)

    @property
    def all_ok(self) -> bool:
        return not self.has_failures


SUITES: dict[str, SuiteSpec] = {
    "wa1": SuiteSpec(
        key="wa1",
        was_ver="1.0",
        md_suffix="10",
        title="W3C WebAssembly 1.0 Official Test Suite",
        source_desc="`vendor/wa-1.0/test/core/`",
        test_dir=VENDOR_DIR / "wa-1.0" / "test",
        grouped=False,
    ),
    "wa2": SuiteSpec(
        key="wa2",
        was_ver="2.0",
        md_suffix="20",
        title="W3C WebAssembly 2.0 Official Test Suite (Core + SIMD)",
        source_desc="`vendor/wa-2.0/test/core/`",
        test_dir=VENDOR_DIR / "wa-2.0" / "test",
        grouped=True,
    ),
    "wa3": SuiteSpec(
        key="wa3",
        was_ver="3.0",
        md_suffix="30",
        title="W3C WebAssembly 3.0 Official Test Suite (Core + GC + Memory64 + Exceptions + Relaxed SIMD + Custom + Legacy)",
        source_desc="`vendor/wa-3.0/test/`",
        test_dir=VENDOR_DIR / "wa-3.0" / "test",
        grouped=True,
    ),
}

CAT_TITLES: dict[str, str] = {
    "core": "Core Specification (`core/*.wast`)",
    "core/simd": "Fixed-Width 128-bit SIMD (`core/simd/*.wast`)",
    "core/gc": "Garbage Collection & Typed References (`core/gc/*.wast`)",
    "core/memory64": "Memory64 & Table64 (`core/memory64/*.wast`)",
    "core/multi-memory": "Multiple Memories (`core/multi-memory/*.wast`)",
    "core/bulk-memory": "Bulk Memory & Table Operations (`core/bulk-memory/*.wast`)",
    "core/exceptions": "Exception Handling (`core/exceptions/*.wast`)",
    "core/relaxed-simd": "Relaxed SIMD (`core/relaxed-simd/*.wast`)",
    "custom": "Custom Annotations & Metadata (`custom/**/*.wast`)",
    "legacy": "Legacy Exceptions [Depreciado pré-Wasm 3.0] (`legacy/**/*.wast`)",
}


def _resolve_caller_path(raw: str) -> Path:
    p = Path(raw)
    return p if p.is_absolute() else (CALLER_CWD / p).resolve()


def _resolve_fluxwast(cli_arg: str | None) -> str | None:
    if cli_arg:
        cand = _resolve_caller_path(cli_arg)
        if cand.is_file():
            return str(cand)
        for base in (RAIZ / cli_arg, BIN_DIR / cli_arg):
            if base.is_file():
                return str(base.resolve())
        return shutil.which(cli_arg)

    for nm in ("fluxwast.exe", "fluxwast"):
        p = BIN_DIR / nm
        if p.is_file():
            return str(p)
    return shutil.which("fluxwast")


def _suite_md_suffix(suite_keys: list[str], flag_all: bool) -> str:
    if flag_all or len(suite_keys) > 1:
        return "ALL"
    return suite_keys[0].upper()


def _default_md_pair(suite_keys: list[str], flag_all: bool) -> tuple[Path, Path]:
    """Retorna (baseline 00.md, relatorio atual 01.md) para --all / --wa1 / --wa2 / --wa3."""
    suf = _suite_md_suffix(suite_keys, flag_all)
    return (
        STANDARTS_DIR / f"compliance_WAST_{suf}00.md",
        STANDARTS_DIR / f"compliance_WAST_{suf}01.md",
    )


def _numbered_md_pair(path: Path) -> tuple[Path, Path]:
    """Retorna (baseline 00.md, atual 01.md) para --out-md customizado."""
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


def _parse_wast_md_baseline(md_path: Path) -> dict[tuple[str, str], dict[str, int | str]]:
    """Extrai resultado tri-estado por (was_ver, arquivo) de um relatorio compliance_wast_*00.md."""
    parsed: dict[tuple[str, str], dict[str, int | str]] = {}
    if not md_path.is_file():
        return parsed
    try:
        text = md_path.read_text(encoding="utf-8-sig", errors="replace")
    except OSError:
        return parsed

    suite_re = re.compile(r"^##\s+.*?\(WA-(\d+\.\d+)\):")
    cur_ver = ""
    for raw in text.splitlines():
        ln = raw.strip()
        m_suite = suite_re.match(ln)
        if m_suite:
            cur_ver = m_suite.group(1)
            continue
        if not ln.startswith("|") or not cur_ver:
            continue
        parts = [c.strip() for c in ln.strip("|").split("|")]
        if len(parts) != 8:
            continue
        fname, c_modrt, c_mal, c_inv, c_lnk, c_exec, c_asserts, c_res = parts
        if not fname.endswith(".wast"):
            continue
        modrt_states = cc.extract_cell_states(c_modrt)
        mod_st = modrt_states[0] if len(modrt_states) >= 1 else cc.ST_FAIL
        rt_st = modrt_states[1] if len(modrt_states) >= 2 else cc.ST_FAIL
        a_ok, a_tot = 0, 0
        if "/" in c_asserts:
            try:
                s_ok, s_tot = c_asserts.split("/", 1)
                a_ok, a_tot = int(s_ok.strip()), int(s_tot.strip())
            except ValueError:
                a_ok, a_tot = 0, 0
        parsed[(cur_ver, fname)] = {
            "mod": mod_st,
            "rt": rt_st,
            "mod+rt": cc.agg_states((mod_st, rt_st)),
            "mal": cc.cell_to_state(c_mal) or cc.ST_FAIL,
            "inv": cc.cell_to_state(c_inv) or cc.ST_FAIL,
            "lnk": cc.cell_to_state(c_lnk) or cc.ST_FAIL,
            "exec": cc.cell_to_state(c_exec) or cc.ST_FAIL,
            "asserts_ok": a_ok,
            "asserts_tot": a_tot,
            "result": cc.cell_to_state(c_res) or cc.ST_FAIL,
        }
    return parsed


def _collect_disabled_legacy_entries(suite_keys: list[str], filter_arg: str | None) -> list[cc.DisabledEntry]:
    """Coleta entradas informativas de `.wast` legacy excluídos via `--no-legacy`."""
    if "wa3" not in suite_keys:
        return []
    spec = SUITES["wa3"]
    if not spec.test_dir.is_dir():
        return []
    root = spec.test_dir.resolve()
    needle = filter_arg.lower() if filter_arg else None
    out: list[cc.DisabledEntry] = []
    for p in sorted(spec.test_dir.glob("legacy/**/*.wast")):
        rel_posix = p.resolve().relative_to(root).as_posix()
        if needle and (needle not in p.name.lower() and needle not in rel_posix.lower()):
            continue
        out.append(
            (
                "WA-3.0",
                rel_posix,
                "legacy",
                "Suíte Legacy Exceptions",
                "SKIP_FLAG",
                "Excluído pela flag `--no-legacy` (especificação depreciada pré-Wasm 3.0)",
            )
        )
    return out


def _classify_cat(spec: SuiteSpec, rel_posix: str) -> str:
    parts = rel_posix.split("/")
    if not spec.grouped:
        return "core"
    if parts[0] == "custom":
        return "custom"
    if parts[0] == "legacy":
        return "legacy"
    if parts[0] == "core" and len(parts) >= 3:
        return f"core/{parts[1]}"
    return "core"


def coletar_wast(
    suite_keys: list[str],
    filter_arg: str | None,
    include_legacy: bool = True,
) -> tuple[list[WastItem], dict[str, list[WastItem]]]:
    """Coleta arquivos `.wast` oficiais das suítes selecionadas (incluindo legacy por padrão)."""
    all_items: list[WastItem] = []
    by_suite: dict[str, list[WastItem]] = {k: [] for k in suite_keys}
    needle = filter_arg.lower() if filter_arg else None
    global_idx = 0

    for key in suite_keys:
        spec = SUITES[key]
        if not spec.test_dir.exists():
            print(f"[ERRO] Diretório oficial não encontrado: {spec.test_dir}", file=sys.stderr)
            continue

        root = spec.test_dir.resolve()
        candidates: list[tuple[str, str, Path]] = []
        for p in spec.test_dir.glob("**/*.wast"):
            rel_posix = p.resolve().relative_to(root).as_posix()
            if rel_posix.startswith("legacy/") and not include_legacy:
                continue
            cat_key = _classify_cat(spec, rel_posix)
            disp = p.name if not spec.grouped else rel_posix
            if needle and (needle not in p.name.lower() and needle not in rel_posix.lower()):
                continue
            candidates.append((cat_key, rel_posix, p))

        candidates.sort(key=lambda t: (0 if t[0] == "core" else 1, t[0].lower(), t[1].lower()))
        suite_idx = 0
        for cat_key, rel_posix, p in candidates:
            disp = p.name if not spec.grouped else rel_posix
            item = WastItem(
                global_idx=global_idx,
                suite_idx=suite_idx,
                suite_key=key,
                was_ver=spec.was_ver,
                cat_key=cat_key,
                path=p,
                display_name=disp,
                rel_posix=rel_posix,
            )
            all_items.append(item)
            by_suite[key].append(item)
            global_idx += 1
            suite_idx += 1

    return all_items, by_suite


# ---------------------------------------------------------------------------
# Execução segura de subprocessos com Job Object Memory Limit no Windows
# ---------------------------------------------------------------------------

if os.name == "nt":
    _K32 = ctypes.WinDLL("kernel32", use_last_error=True)

    class _IO_COUNTERS(ctypes.Structure):
        _fields_ = [
            ("ReadOperationCount", ctypes.c_ulonglong),
            ("WriteOperationCount", ctypes.c_ulonglong),
            ("OtherOperationCount", ctypes.c_ulonglong),
            ("ReadTransferCount", ctypes.c_ulonglong),
            ("WriteTransferCount", ctypes.c_ulonglong),
            ("OtherTransferCount", ctypes.c_ulonglong),
        ]

    class _JOBOBJECT_BASIC_LIMIT_INFORMATION(ctypes.Structure):
        _fields_ = [
            ("PerProcessUserTimeLimit", ctypes.c_longlong),
            ("PerJobUserTimeLimit", ctypes.c_longlong),
            ("LimitFlags", wintypes.DWORD),
            ("MinimumWorkingSetSize", ctypes.c_size_t),
            ("MaximumWorkingSetSize", ctypes.c_size_t),
            ("ActiveProcessLimit", wintypes.DWORD),
            ("Affinity", ctypes.c_size_t),
            ("PriorityClass", wintypes.DWORD),
            ("SchedulingClass", wintypes.DWORD),
        ]

    class _JOBOBJECT_EXTENDED_LIMIT_INFORMATION(ctypes.Structure):
        _fields_ = [
            ("BasicLimitInformation", _JOBOBJECT_BASIC_LIMIT_INFORMATION),
            ("IoInfo", _IO_COUNTERS),
            ("ProcessMemoryLimit", ctypes.c_size_t),
            ("JobMemoryLimit", ctypes.c_size_t),
            ("PeakProcessMemoryUsed", ctypes.c_size_t),
            ("PeakJobMemoryUsed", ctypes.c_size_t),
        ]

    _JOB_OBJECT_LIMIT_PROCESS_MEMORY = 0x00000100
    _JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x00002000
    _JobObjectExtendedLimitInformation = 9

    _K32.CreateJobObjectW.argtypes = [wintypes.LPVOID, wintypes.LPCWSTR]
    _K32.CreateJobObjectW.restype = wintypes.HANDLE
    _K32.SetInformationJobObject.argtypes = [
        wintypes.HANDLE,
         ctypes.c_int,
        wintypes.LPVOID,
        wintypes.DWORD,
    ]
    _K32.SetInformationJobObject.restype = wintypes.BOOL
    _K32.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
    _K32.AssignProcessToJobObject.restype = wintypes.BOOL
    _K32.CloseHandle.argtypes = [wintypes.HANDLE]
    _K32.CloseHandle.restype = wintypes.BOOL


def _run_bounded(cmd: list[str], timeout_s: int, max_mem_bytes: int = MAX_CHILD_MEM_BYTES) -> tuple[int, str, str, bool]:
    """Executa `fluxwast` com timeout e teto de RAM por processo (padrao 4.0 GiB)."""
    job_handle = None
    proc = subprocess.Popen(
        cmd,
        cwd=str(RAIZ),
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    try:
        if os.name == "nt" and max_mem_bytes > 0:
            jh = _K32.CreateJobObjectW(None, None)
            if jh:
                info = _JOBOBJECT_EXTENDED_LIMIT_INFORMATION()
                info.BasicLimitInformation.LimitFlags = (
                    _JOB_OBJECT_LIMIT_PROCESS_MEMORY | _JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                )
                info.ProcessMemoryLimit = max_mem_bytes
                if _K32.SetInformationJobObject(
                    jh,
                    _JobObjectExtendedLimitInformation,
                    ctypes.byref(info),
                    ctypes.sizeof(info),
                ):
                    if _K32.AssignProcessToJobObject(jh, int(proc._handle)):
                        job_handle = jh
                    else:
                        _K32.CloseHandle(jh)
                else:
                    _K32.CloseHandle(jh)

        out, err = proc.communicate(timeout=timeout_s)
        return proc.returncode, out or "", err or "", False
    except subprocess.TimeoutExpired:
        proc.kill()
        out, err = proc.communicate()
        return -1, out or "", err or "", True
    finally:
        if job_handle is not None:
            _K32.CloseHandle(job_handle)


def _one_line(text: str, limit: int = 180) -> str:
    clean = " ".join(text.split())
    if len(clean) <= limit:
        return clean
    return clean[: limit - 3] + "..."


def avaliar_wast(
    fluxwast: str,
    item: WastItem,
    timeout_s: int,
    no_roundtrip: bool,
    max_errors: int,
    max_mem_bytes: int = MAX_CHILD_MEM_BYTES,
) -> WastResult:
    """Executa `bin/fluxwast.exe --machine` sobre um arquivo `.wast`."""
    t0 = time.monotonic()
    cmd = [
        fluxwast,
        "--machine",
        "-s",
        item.was_ver,
        "--max-errors",
        str(max_errors),
    ]
    if no_roundtrip:
        cmd.append("--no-roundtrip")
    cmd.append(str(item.path))

    rc, stdout, stderr, timed_out = _run_bounded(cmd, timeout_s, max_mem_bytes=max_mem_bytes)
    elapsed = time.monotonic() - t0

    dis_reasons: dict[str, tuple[str, str]] = {}
    if no_roundtrip:
        dis_reasons["rt"] = ("SKIP_FLAG", "Roundtrip `was2wat -> wat2was` desabilitado via `--no-roundtrip`")

    if timed_out:
        return WastResult(
            item=item,
            proc_ok=False,
            mod_ok=0,
            mod_tot=1,
            rt_ok=0,
            rt_tot=0 if no_roundtrip else 1,
            mal_ok=0,
            mal_tot=0,
            inv_ok=0,
            inv_tot=0,
            lnk_ok=0,
            lnk_tot=0,
            exec_ok=0,
            exec_tot=0,
            errors=[WastError(item.display_name, "TIMEOUT", 0, f"TIMEOUT após {timeout_s}s")],
            elapsed_s=elapsed,
            no_roundtrip=no_roundtrip,
            disabled_reasons=dis_reasons,
        )

    stats: dict[str, int] = {}
    has_stat = False
    errs: list[WastError] = []

    for raw_ln in stdout.splitlines():
        ln = raw_ln.strip()
        if ln.startswith("FLUXWAST_STAT|"):
            has_stat = True
            for kv in ln.split("|")[1:]:
                if "=" in kv:
                    k, v = kv.split("=", 1)
                    if k != "ver":
                        try:
                            stats[k] = int(v)
                        except ValueError:
                            stats[k] = 0
        elif ln.startswith("FLUXWAST_ERR|"):
            parts = ln.split("|", 3)
            if len(parts) == 4:
                try:
                    lno = int(parts[2])
                except ValueError:
                    lno = 0
                errs.append(WastError(item.display_name, parts[1], lno, parts[3]))

    if not has_stat:
        msg = _one_line(f"{stderr} {stdout}".strip()) or f"processo encerrou sem protocolo (rc={rc})"
        return WastResult(
            item=item,
            proc_ok=False,
            mod_ok=0,
            mod_tot=1,
            rt_ok=0,
            rt_tot=0 if no_roundtrip else 1,
            mal_ok=0,
            mal_tot=0,
            inv_ok=0,
            inv_tot=0,
            lnk_ok=0,
            lnk_tot=0,
            exec_ok=0,
            exec_tot=0,
            errors=[WastError(item.display_name, "PROC_CRASH", 0, f"rc={rc} — {msg}")],
            elapsed_s=elapsed,
            no_roundtrip=no_roundtrip,
            disabled_reasons=dis_reasons,
        )

    return WastResult(
        item=item,
        proc_ok=True,
        mod_ok=stats.get("mod_ok", 0),
        mod_tot=stats.get("mod_tot", 0),
        rt_ok=stats.get("rt_ok", 0),
        rt_tot=stats.get("rt_tot", 0),
        mal_ok=stats.get("mal_ok", 0),
        mal_tot=stats.get("mal_tot", 0),
        inv_ok=stats.get("inv_ok", 0),
        inv_tot=stats.get("inv_tot", 0),
        lnk_ok=stats.get("lnk_ok", 0),
        lnk_tot=stats.get("lnk_tot", 0),
        exec_ok=stats.get("exec_ok", 0),
        exec_tot=stats.get("exec_tot", 0),
        errors=errs,
        elapsed_s=elapsed,
        no_roundtrip=no_roundtrip,
        disabled_reasons=dis_reasons,
    )


# ---------------------------------------------------------------------------
# Formatação Visual (Console + Markdown com relatório sintético e erros ao final)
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


def _icon1(st: str | bool) -> str:
    return cc.state_icon(st)


def _icon2(st1: str | bool, st2: str | bool) -> str:
    return cc.pair_icon(st1, st2)


def _md_cell(res: WastResult, col: str) -> str:
    if col == "mod+rt":
        return f"  {_icon2(*res.pair_mod_rt())}  "
    if col == "mal":
        return f"   {_icon1(res.sub_state('mal'))}   "
    if col == "inv":
        return f"  {_icon1(res.sub_state('inv'))}  "
    if col == "lnk":
        return f"   {_icon1(res.sub_state('lnk'))}   "
    if col == "exec":
        return f"   {_icon1(res.sub_state('exec'))}  "
    if col == "asserts":
        s = f"{res.asserts_ok}/{res.asserts_tot}"
        w = len(MD_HEAD["asserts"])
        if len(s) >= w:
            return s
        pad_l = (w - len(s)) // 2
        pad_r = w - len(s) - pad_l
        return (" " * pad_l) + s + (" " * pad_r)
    return f"  {_icon1(res.result_state)}   "


def _md_header(col_width: int) -> list[str]:
    hdr = "| " + "arquivo".ljust(col_width) + " | " + " | ".join(MD_HEAD[c] for c in DISPLAY_COLS) + " |"
    sep = "| " + "-" * col_width + " | " + " | ".join("-" * MD_SEP[c] for c in DISPLAY_COLS) + " |"
    return [hdr, sep]


def _md_row(name: str, res: WastResult, col_width: int) -> str:
    cells = [name.ljust(col_width), *(_md_cell(res, c) for c in DISPLAY_COLS)]
    return "| " + " | ".join(cells) + " |"


def _collect_disabled_entries(
    items_res: list[WastResult],
    extra_disabled: list[cc.DisabledEntry] | None = None,
) -> list[cc.DisabledEntry]:
    entries: list[cc.DisabledEntry] = []
    for r in items_res:
        suite_lbl = f"WA-{r.item.was_ver}"
        for sk in SUB_CHECKS:
            if r.sub_state(sk) == cc.ST_DISABLED:
                cat, reason = r.disabled_reasons.get(sk, ("SKIP_FLAG", f"Sub-check `{sk}` não habilitado"))
                entries.append((suite_lbl, r.item.display_name, sk, SUB_LABELS.get(sk, sk), cat, reason))
    if extra_disabled:
        entries.extend(extra_disabled)
    return entries


def _append_synthetic_summary_md(
    lines: list[str],
    items_res: list[WastResult],
    heading: str = "",
    *,
    show_disabled_section: bool = True,
    extra_disabled: list[cc.DisabledEntry] | None = None,
) -> None:
    total = len(items_res)
    if total == 0:
        return
    if heading:
        lines.append(f"### {heading}")
        lines.append("")

    col_w_1 = 7
    verd_w = max(14, len(str(total)))
    aprov_w = max(9, len(str(total)))
    rep_w = max(10, len(str(total)))
    dis_w = max(8, len(str(total)))
    tot_w_1 = max(5, len(str(total)))
    taxa_w = 7
    stat_w = 6
    lines.append("#### Resumo por Coluna (Arquivos `.wast`)")
    lines.append("")
    lines.append(
        f"| {' Coluna':<{col_w_1}} | {'Verdes (OK+🟦)':>{verd_w}} | {'Aprovados':>{aprov_w}} | {'Reprovados':>{rep_w}} | {'Não Hab.':>{dis_w}} | {'Total':>{tot_w_1}} | {'Taxa':<{taxa_w}} | {'Status':<{stat_w}} |"
    )
    lines.append(
        f"| {'-' * col_w_1} | {'-' * verd_w} | {'-' * aprov_w} | {'-' * rep_w} | {'-' * dis_w} | {'-' * tot_w_1} | {'-' * taxa_w} | {'-' * stat_w} |"
    )
    for col in ("mod+rt", "mal", "inv", "lnk", "exec", "result"):
        ok_cnt, fail_cnt, dis_cnt, _hab_cnt, tot_cnt = cc.count_states(r.col_state(col) for r in items_res)
        green_cnt = ok_cnt + dis_cnt
        rate_s = cc.format_green_rate(ok_cnt, fail_cnt, dis_cnt, width=taxa_w)
        ic = _icon1(cc.summary_col_state(ok_cnt, fail_cnt, dis_cnt))
        lines.append(
            f"| {col:<{col_w_1}} | {green_cnt:>{verd_w}} | {ok_cnt:>{aprov_w}} | {fail_cnt:>{rep_w}} | {dis_cnt:>{dis_w}} | {tot_cnt:>{tot_w_1}} | {rate_s} |   {ic}   |"
        )
    lines.append("")

    lines.append("#### Contagem Granular de Diretivas e Asserções Normativas W3C")
    lines.append("")
    rt_dis_cnt = sum(1 for r in items_res if r.sub_state("rt") == cc.ST_DISABLED)
    rt_all_dis = rt_dis_cnt == total
    cat_pairs: list[tuple[str, int, int, int, bool]] = [
        ("Módulos Positivos (`mod`)", sum(r.mod_ok for r in items_res), sum(r.mod_tot for r in items_res), 0, False),
        (
            "Roundtrip `was2wat -> wat2was` (`rt`)",
            sum(r.rt_ok for r in items_res),
            sum(r.rt_tot for r in items_res),
            rt_dis_cnt,
            rt_all_dis,
        ),
        ("Rejeição Léxica/Binária (`mal`)", sum(r.mal_ok for r in items_res), sum(r.mal_tot for r in items_res), 0, False),
        ("Rejeição de Validação (`inv`)", sum(r.inv_ok for r in items_res), sum(r.inv_tot for r in items_res), 0, False),
        ("Linkagem & Registro (`lnk`)", sum(r.lnk_ok for r in items_res), sum(r.lnk_tot for r in items_res), 0, False),
        ("Execução & Asserções (`exec`)", sum(r.exec_ok for r in items_res), sum(r.exec_tot for r in items_res), 0, False),
    ]
    tot_a_ok = sum(r.asserts_ok for r in items_res)
    tot_a_all = sum(r.asserts_tot for r in items_res)
    all_proc_ok = all(r.proc_ok for r in items_res)

    cat_w = max(37, max(len(lbl) for lbl, _, _, _, _ in cat_pairs), len("TOTAL DE DIRETIVAS W3C (`asserts`)"))
    ok_w_2 = max(9, len(str(tot_a_ok)), *(len(str(ok_c)) for _, ok_c, _, _, _ in cat_pairs))
    tot_w_2 = max(5, len(str(tot_a_all)), *(len(str(tot_c)) for _, _, tot_c, _, _ in cat_pairs))

    lines.append(
        f"| {'Categoria Normativa'.center(cat_w)} | {'Aprovadas':>{ok_w_2}} | {'Total':>{tot_w_2}} | {'Não Hab.':>{dis_w}} | {'Taxa':<{taxa_w}} | {'Status':<{stat_w}} |"
    )
    lines.append(
        f"| {'-' * cat_w} | {'-' * ok_w_2} | {'-' * tot_w_2} | {'-' * dis_w} | {'-' * taxa_w} | {'-' * stat_w} |"
    )
    for lbl, ok_c, tot_c, dis_f, all_dis_f in cat_pairs:
        if all_dis_f:
            ic_dis = _icon1(all_proc_ok)
            lines.append(
                f"| {lbl:<{cat_w}} | {0:>{ok_w_2}} | {0:>{tot_w_2}} | {f'{dis_f} arq':>{dis_w}} | {'100.00%'.rjust(taxa_w)} |     {ic_dis} |"
            )
            continue
        pct = (100.0 * ok_c / tot_c) if tot_c > 0 else 100.0
        ic = _icon1(ok_c == tot_c and all_proc_ok)
        dis_cell = f"{dis_f} arq" if dis_f else "0"
        lines.append(
            f"| {lbl:<{cat_w}} | {ok_c:>{ok_w_2}} | {tot_c:>{tot_w_2}} | {dis_cell:>{dis_w}} | {pct:>6.2f}% |     {ic} |"
        )
    pct_a = (100.0 * tot_a_ok / tot_a_all) if tot_a_all > 0 else 100.0
    ic_a = _icon1(tot_a_ok == tot_a_all and all_proc_ok)
    lines.append(
        f"| {'TOTAL DE DIRETIVAS W3C (`asserts`)':<{cat_w}} | {tot_a_ok:>{ok_w_2}} | {tot_a_all:>{tot_w_2}} | {'0':>{dis_w}} | {pct_a:>6.2f}% |     {ic_a} |"
    )
    lines.append("")

    dis_entries = _collect_disabled_entries(items_res, extra_disabled=extra_disabled)
    if show_disabled_section or dis_entries:
        cc.append_disabled_section_md(lines, dis_entries)

    err_cats = Counter(e.cat for r in items_res for e in r.errors)
    if err_cats:
        lines.append("#### Categorias de Evidências / Falhas Levantadas")
        lines.append("")
        lines.append("| Categoria | Ocorrências Reportadas |")
        lines.append("| :--- | ---: |")
        for cat, cnt in sorted(err_cats.items(), key=lambda kv: (-kv[1], kv[0])):
            lines.append(f"| `{cat}` | {cnt} |")
        lines.append("")


def _append_regression_md(
    lines: list[str],
    all_committed: list[WastResult],
    baseline: dict[tuple[str, str], dict[str, int | str]],
    base_md: Path | None,
    cur_md: Path | None,
) -> tuple[int, int]:
    """Anexa secao de regressao tri-estado vs baseline fixa 00.md (padrao compliance_CA.py)."""
    if base_md is None or cur_md is None:
        return 0, 0
    base_rel = _fmt_rel_display(base_md)
    cur_rel = _fmt_rel_display(cur_md)
    lines.append("## 📊 Relatório de Regressão vs Baseline Fixa")
    lines.append("")
    lines.append(f"- **Baseline de referência (fixa):** `{base_rel}`")
    lines.append(f"- **Relatório atual:** `{cur_rel}`")
    lines.append("")

    if not baseline:
        if not base_md.is_file():
            lines.append(f"> ⚠️ Arquivo baseline `{base_rel}` não encontrado; comparação de regressão indisponível.")
        else:
            lines.append(f"> ⚠️ Nenhuma métrica válida extraída de `{base_rel}`; comparação de regressão indisponível.")
        lines.append("")
        return 0, 0

    cur_map: dict[tuple[str, str], WastResult] = {
        (r.item.was_ver, r.item.display_name): r for r in all_committed
    }
    lines.append("| Métrica | Baseline 00 | Atual 01 | Delta |")
    lines.append("| :--- | ---: | ---: | ---: |")
    for col in ("mod+rt", "mal", "inv", "lnk", "exec", "result"):
        b_ok, _b_f, b_dis, _b_hab, b_tot = cc.count_states(cc.normalize_state(row.get(col, cc.ST_FAIL)) for row in baseline.values())
        c_ok, _c_f, c_dis, _c_hab, c_tot = cc.count_states(r.col_state(col) for r in all_committed)
        b_green = b_ok + b_dis
        c_green = c_ok + c_dis
        diff = c_green - b_green
        d_str = "=" if diff == 0 else (f"+{diff}" if diff > 0 else str(diff))
        base_s = f"{b_green}/{b_tot}" + (f" ({b_dis} {MD_DISABLED})" if b_dis else "")
        cur_s = f"{c_green}/{c_tot}" + (f" ({c_dis} {MD_DISABLED})" if c_dis else "")
        lines.append(f"| `{col}` | {base_s} | {cur_s} | {d_str} |")
    old_a_ok = sum(int(row.get("asserts_ok", 0)) for row in baseline.values())
    old_a_tot = sum(int(row.get("asserts_tot", 0)) for row in baseline.values())
    new_a_ok = sum(r.asserts_ok for r in all_committed)
    new_a_tot = sum(r.asserts_tot for r in all_committed)
    diff_a = new_a_ok - old_a_ok
    da_str = "=" if diff_a == 0 else (f"+{diff_a}" if diff_a > 0 else str(diff_a))
    lines.append(f"| `asserts` | {old_a_ok}/{old_a_tot} | {new_a_ok}/{new_a_tot} | {da_str} |")
    lines.append("")

    reg_items: list[str] = []
    imp_items: list[str] = []
    scope_items: list[str] = []
    added_items: list[str] = []
    removed_items = [f"`[WA-{v}] {fn}`" for (v, fn) in baseline if (v, fn) not in cur_map]

    for (ver, fn), r in cur_map.items():
        old = baseline.get((ver, fn))
        if old is None:
            added_items.append(f"`[WA-{ver}] {fn}`")
            continue
        regs_fn: list[str] = []
        imps_fn: list[str] = []
        scope_fn: list[str] = []
        for col in ("mod+rt", "mal", "inv", "lnk", "exec", "result"):
            old_st = cc.normalize_state(old.get(col, cc.ST_FAIL))
            new_st = r.col_state(col)
            tr = cc.classify_transition(old_st, new_st)
            if tr == "REGRESSION":
                regs_fn.append(f"{col}: ✅→❌")
            elif tr == "REGRESSION_NEW_ENABLE":
                regs_fn.append(f"{col}: {MD_DISABLED}→❌")
            elif tr == "IMPROVEMENT":
                imps_fn.append(f"{col}: ❌→✅")
            elif tr in ("SCOPE_DISABLED", "SCOPE_DISABLED_FROM_FAIL", "SCOPE_ENABLED"):
                scope_fn.append(f"{col}: {cc.state_icon(old_st)}→{cc.state_icon(new_st)}")
        oa_ok, oa_tot = int(old.get("asserts_ok", 0)), int(old.get("asserts_tot", 0))
        if r.asserts_ok < oa_ok:
            regs_fn.append(f"asserts: {oa_ok}/{oa_tot}→{r.asserts_ok}/{r.asserts_tot}")
        elif r.asserts_ok > oa_ok:
            imps_fn.append(f"asserts: {oa_ok}/{oa_tot}→{r.asserts_ok}/{r.asserts_tot}")
        if regs_fn:
            reg_items.append(f"`[WA-{ver}] {fn}` ({', '.join(regs_fn)})")
        if imps_fn:
            imp_items.append(f"`[WA-{ver}] {fn}` ({', '.join(imps_fn)})")
        if scope_fn:
            scope_items.append(f"`[WA-{ver}] {fn}` ({', '.join(scope_fn)})")

    lines.append(f"### ❌ Regressões Detectadas (✅/{MD_DISABLED} → ❌): {len(reg_items)}")
    lines.append("")
    if reg_items:
        lines.extend([f"- {it}" for it in reg_items])
    else:
        lines.append(f"Nenhuma regressão detectada em relação à baseline `{base_rel}`.")
    lines.append("")

    lines.append(f"### ✅ Melhorias Detectadas (❌ → ✅): {len(imp_items)}")
    lines.append("")
    if imp_items:
        lines.extend([f"- {it}" for it in imp_items])
    else:
        lines.append("Nenhuma melhoria pontual em relação à baseline.")
    lines.append("")

    if scope_items:
        lines.append(f"### {MD_DISABLED} Mudanças de Habilitação / Escopo vs Baseline: {len(scope_items)}")
        lines.append("")
        lines.extend([f"- {it}" for it in scope_items])
        lines.append("")

    if added_items or removed_items:
        lines.append("### 📂 Diferenças de Conjunto de Arquivos vs Baseline")
        lines.append("")
        if added_items:
            lines.append(f"- **Adicionados ({len(added_items)}):** {', '.join(added_items)}")
        if removed_items:
            lines.append(f"- **Removidos ({len(removed_items)}):** {', '.join(removed_items)}")
        lines.append("")

    return len(reg_items), len(imp_items)


def render_markdown(
    suite_keys: list[str],
    by_suite_items: dict[str, list[WastItem]],
    committed_by_idx: dict[int, WastResult],
    total_count: int,
    fluxwast_path: str,
    started_at: str,
    finished: bool,
    baseline: dict[tuple[str, str], dict[str, int | str]] | None = None,
    base_md: Path | None = None,
    out_md: Path | None = None,
    extra_disabled: list[cc.DisabledEntry] | None = None,
) -> str:
    """Constrói o relatório Markdown completo da validação oficial W3C `.wast`."""
    done_count = len(committed_by_idx)
    status_lbl = (
        f"Concluído ({done_count}/{total_count} arquivos `.wast`)"
        if finished
        else f"Em execução em tempo real ({done_count}/{total_count} arquivos `.wast` processados)"
    )
    suites_str = ", ".join(SUITES[k].source_desc for k in suite_keys)
    lines: list[str] = [
        "# 📊 Conformidade Oficial W3C WebAssembly Test Suite (`compliance_wast.py`)",
        "",
        f"> **Status**: {status_lbl} | **Atualizado em**: `{datetime.now().strftime('%Y-%m-%d %H:%M:%S')}` (início `{started_at}`)",
        f"> **Acervo Oficial W3C**: {suites_str}",
        f"> **Executor Interno**: `{fluxwast_path}` (100% engines nativas `Was1`, `Was2` e `Was3` em FDSL)",
        f"> **Colunas**: `mod+rt` (1º montagem/decodificação + validação + instanciação dos módulos positivos; 2º roundtrip normativo `was2wat -> wat2was`) | `mal` (`assert_malformed`) | `inv` (`assert_invalid`) | `lnk` (`register` + `spectest` + `assert_unlinkable`) | `exec` (`invoke`/`get` + `assert_return`/`assert_trap`/`assert_exception`/`assert_exhaustion`) | `asserts` (`aprovadas/total`) | `result` (`✅` se habilitados verdes, `{MD_DISABLED}` se não habilitado)",
        "",
    ]

    all_committed: list[WastResult] = []
    for key in suite_keys:
        spec = SUITES[key]
        suite_items = by_suite_items.get(key, [])
        suite_res = [committed_by_idx[it.global_idx] for it in suite_items if it.global_idx in committed_by_idx]
        all_committed.extend(suite_res)

        lines.append(f"## 📦 Suíte {key.upper()} (WA-{spec.was_ver}): {spec.title} ({len(suite_res)}/{len(suite_items)})")
        lines.append("")
        if not suite_items:
            lines.append("_Nenhum arquivo `.wast` selecionado nesta suíte._")
            lines.append("")
            continue
        if not suite_res:
            lines.append("_Aguardando conclusão dos primeiros arquivos `.wast`..._")
            lines.append("")
            continue

        col_w = max([FILE_COL_WIDTH] + [len(r.item.display_name) for r in suite_res])
        if not spec.grouped:
            for start in range(0, len(suite_res), PAGE_SIZE):
                chunk = suite_res[start : start + PAGE_SIZE]
                lines.append(f"### Tabela de conformidade — página {start // PAGE_SIZE + 1}")
                lines.append("")
                lines.extend(_md_header(col_w))
                for r in chunk:
                    lines.append(_md_row(r.item.display_name, r, col_w))
                lines.append("")
        else:
            grouped_rows: dict[str, list[WastResult]] = {}
            for r in suite_res:
                grouped_rows.setdefault(r.item.cat_key, []).append(r)
            ordered_cats = sorted(grouped_rows.keys(), key=lambda c: (0 if c == "core" else 1, c.lower()))
            for cat_key in ordered_cats:
                titulo = CAT_TITLES.get(cat_key, f"Subpasta `{cat_key}`")
                lines.append(f"### Tabela de conformidade — {titulo}")
                lines.append("")
                lines.extend(_md_header(col_w))
                for r in grouped_rows[cat_key]:
                    lines.append(_md_row(r.item.display_name, r, col_w))
                lines.append("")

        if len(suite_keys) > 1:
            suite_extra = [e for e in (extra_disabled or []) if e[0] == f"WA-{spec.was_ver}"]
            _append_synthetic_summary_md(
                lines,
                suite_res,
                heading=f"Relatório Sintético — WA-{spec.was_ver}",
                show_disabled_section=False,
                extra_disabled=suite_extra,
            )

    lines.append("## 📈 Relatório Sintético Consolidado")
    lines.append("")
    if all_committed:
        _append_synthetic_summary_md(lines, all_committed, show_disabled_section=True, extra_disabled=extra_disabled)
    else:
        lines.append("_Nenhum arquivo concluído ainda._")
        lines.append("")

    if finished and all_committed and base_md is not None and out_md is not None:
        _append_regression_md(lines, all_committed, baseline or {}, base_md, out_md)

    failed_files = [r for r in all_committed if r.has_failures]
    total_err_entries = sum(len(r.errors) for r in failed_files)
    lines.append(
        f"## 🔍 Detalhamento de Erros e Evidências ({len(failed_files)} arquivo(s) com divergência / {total_err_entries} evidência(s) listada(s))"
    )
    lines.append("")
    if not failed_files:
        lines.append("Nenhuma falha ou divergência detectada em nenhuma diretiva W3C `.wast`.")
        lines.append("")
    else:
        for idx_f, r in enumerate(failed_files, 1):
            sk = f"WA-{r.item.was_ver}"
            counts = (
                f"mod={r.mod_ok}/{r.mod_tot}, rt={r.rt_ok}/{r.rt_tot}, "
                f"mal={r.mal_ok}/{r.mal_tot}, inv={r.inv_ok}/{r.inv_tot}, "
                f"lnk={r.lnk_ok}/{r.lnk_tot}, exec={r.exec_ok}/{r.exec_tot}"
            )
            lines.append(f"{idx_f}. **[{sk}] `{r.item.display_name}`** (`{counts}`):")
            for e in r.errors:
                loc = f"L{e.line_no}" if e.line_no > 0 else "PROC"
                lines.append(f"   - `[{e.cat} @ {loc}]` {e.msg}")
        lines.append("")

    return "\n".join(lines).rstrip() + "\n"


def _imprimir_cabecalho_suite(spec: SuiteSpec, items: list[WastItem]) -> tuple[int, int]:
    total = len(items)
    name_w = max([FILE_COL_WIDTH] + [len(it.display_name) for it in items])
    print(f"\n[*] Suíte {spec.key.upper()} (WA-{spec.was_ver}): {spec.title} ({total} arquivo(s))", flush=True)
    w_tot = cc.print_console_table_header(total, name_w, [MD_HEAD[c] for c in DISPLAY_COLS])
    return name_w, w_tot


def _imprimir_linha_console(
    suite_done: int,
    suite_total: int,
    res: WastResult,
    name_w: int,
    w_tot: int,
) -> None:
    cells = [_md_cell(res, c) for c in DISPLAY_COLS]
    print(
        cc.format_console_progress_row(suite_done, suite_total, w_tot, res.item.display_name, name_w, cells),
        flush=True,
    )


def _imprimir_resumo_console(
    results: list[WastResult],
    md_path: Path | None,
    base_md: Path | None = None,
    extra_disabled: list[cc.DisabledEntry] | None = None,
) -> None:
    print()
    print("=" * 90)
    print("RELATÓRIO SINTÉTICO — W3C WEBASSEMBLY OFFICIAL .WAST SUITE (100% INTERNO THEFLUX)")
    print("=" * 90)
    total = len(results)
    if total == 0:
        print("Nenhum arquivo .wast executado.")
        return

    print("1) Resumo por Coluna (arquivos .wast — Verdes [Corretos + Não Hab.] / Total):")
    for col in ("mod+rt", "mal", "inv", "lnk", "exec", "result"):
        ok_c, fail_c, dis_c, _hab_c, tot_c = cc.count_states(r.col_state(col) for r in results)
        green_c = ok_c + dis_c
        rate_s = cc.format_green_rate(ok_c, fail_c, dis_c)
        ic = _icon1(cc.summary_col_state(ok_c, fail_c, dis_c))
        dis_note = cc.format_status_notes(fail_c, dis_c)
        print(f"   {col:<10}: {ic} {green_c:>4}/{tot_c:<4} ({rate_s}){dis_note}")

    gg = sum(1 for r in results if r.pair_mod_rt() == (cc.ST_PASS, cc.ST_PASS))
    gr = sum(1 for r in results if r.pair_mod_rt() == (cc.ST_PASS, cc.ST_FAIL))
    rg = sum(1 for r in results if r.pair_mod_rt() == (cc.ST_FAIL, cc.ST_PASS))
    rr = sum(1 for r in results if r.pair_mod_rt() == (cc.ST_FAIL, cc.ST_FAIL))
    dis_p = sum(1 for r in results if cc.ST_DISABLED in r.pair_mod_rt())
    dis_pair_note = f"  {MD_DISABLED}={dis_p}" if dis_p else ""
    print(f"\n2) Coluna Dupla mod+rt: ✅✅={gg}  ✅❌={gr}  ❌✅={rg}  ❌❌={rr}{dis_pair_note}")

    print("\n3) Diretivas e Asserções Oficiais W3C:")
    rt_all_dis = all(r.sub_state("rt") == cc.ST_DISABLED for r in results)
    for lbl, ok_c, tot_c, is_dis in (
        ("mod  (módulos positivos)", sum(r.mod_ok for r in results), sum(r.mod_tot for r in results), False),
        ("rt   (was2wat -> wat2was)", sum(r.rt_ok for r in results), sum(r.rt_tot for r in results), rt_all_dis),
        ("mal  (assert_malformed)", sum(r.mal_ok for r in results), sum(r.mal_tot for r in results), False),
        ("inv  (assert_invalid)", sum(r.inv_ok for r in results), sum(r.inv_tot for r in results), False),
        ("lnk  (register/unlinkable)", sum(r.lnk_ok for r in results), sum(r.lnk_tot for r in results), False),
        ("exec (assert_return/trap/..)", sum(r.exec_ok for r in results), sum(r.exec_tot for r in results), False),
    ):
        if is_dis:
            print(f"   {lbl:<30}: ✅ {'100.00%'}  [{total} não hab.]")
        else:
            pct = (100.0 * ok_c / tot_c) if tot_c > 0 else 100.0
            print(f"   {lbl:<30}: {ok_c:>7}/{tot_c:<7} ({pct:6.2f}%)")

    tot_ok = sum(r.asserts_ok for r in results)
    tot_all = sum(r.asserts_tot for r in results)
    pct_all = (100.0 * tot_ok / tot_all) if tot_all > 0 else 100.0
    print(f"   {'TOTAL ASSERTS W3C':<30}: {tot_ok:>7}/{tot_all:<7} ({pct_all:6.2f}%)")

    cc.print_disabled_section_console(_collect_disabled_entries(results, extra_disabled=extra_disabled))

    err_cats = Counter(e.cat for r in results for e in r.errors)
    if err_cats:
        print("\n4) Categorias de Evidências Levantadas:")
        for cat, cnt in sorted(err_cats.items(), key=lambda kv: (-kv[1], kv[0])):
            print(f"   {cat:<20}: {cnt}")

    print("-" * 90)
    if md_path is not None:
        print(f"Relatório gravado (Atual 01) : {md_path}")
    if base_md is not None:
        st_b = "validada" if base_md.is_file() else "não encontrada"
        print(f"Baseline fixa (00)           : {base_md} ({st_b})")

    failed_files = [r for r in results if r.has_failures]
    if failed_files:
        print(f"\nARQUIVOS COM EVIDÊNCIAS DE FALHA ({len(failed_files)} arquivo(s)):")
        for r in failed_files:
            print(
                f"  - [WA-{r.item.was_ver}] {r.item.display_name} "
                f"(asserts={r.asserts_ok}/{r.asserts_tot}, rt={r.rt_ok}/{r.rt_tot}):"
            )
            for e in r.errors[:8]:
                loc = f"L{e.line_no}" if e.line_no > 0 else "PROC"
                print(f"      [{e.cat} @ {loc}] {e.msg}")
            if len(r.errors) > 8:
                print(f"      ... (+{len(r.errors) - 8} evidência(s) no relatório Markdown)")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Validador oficial W3C WebAssembly (.wast) 100% interno (mod+rt | mal | inv | lnk | exec | asserts | result)."
    )
    parser.add_argument("--wa1", action="store_true", help="Executa vendor/wa-1.0/test/core (73 arquivos .wast)")
    parser.add_argument("--wa2", action="store_true", help="Executa vendor/wa-2.0/test/core (148 arquivos .wast)")
    parser.add_argument("--wa3", action="store_true", help="Executa vendor/wa-3.0/test completo com legacy (265 arquivos .wast)")
    parser.add_argument(
        "--all",
        action="store_true",
        help="Executa todas as suítes (--wa1, --wa2 e --wa3) gravando em compliance_wast_ALL01.md (486 arquivos .wast)",
    )
    parser.add_argument(
        "--include-legacy",
        action="store_true",
        dest="include_legacy",
        default=True,
        help="Inclui vendor/wa-3.0/test/legacy (ativo por padrão; mantido por compatibilidade)",
    )
    parser.add_argument(
        "--no-legacy",
        action="store_false",
        dest="include_legacy",
        help="Exclui vendor/wa-3.0/test/legacy (4 arquivos depreciados pré-try_table)",
    )
    parser.add_argument("--filter", "-f", type=str, default=None, help="Filtra arquivos .wast por substring")
    parser.add_argument("--jobs", "-j", type=int, default=2, help="Número de workers paralelos (padrão seguro: 2)")
    parser.add_argument("--timeout", type=int, default=300, help="Timeout em segundos por arquivo .wast (padrão: 300)")
    parser.add_argument("--no-roundtrip", action="store_true", help="Pula checagem was2wat -> wat2was nos módulos positivos")
    parser.add_argument("--max-errors", type=int, default=30, help="Máximo de erros detalhados por arquivo .wast (padrão: 30)")
    parser.add_argument("--max-mem-mb", type=int, default=4096, help="Limite de RAM em MB por subprocesso fluxwast (padrão: 4096)")
    parser.add_argument("--fluxwast", type=str, default=None, help="Caminho alternativo para bin/fluxwast.exe")
    parser.add_argument("--out-md", type=str, default=None, help="Caminho customizado do relatório Markdown")
    parser.add_argument("--no-md", action="store_true", help="Não grava relatório Markdown em disco")
    return parser


def main() -> int:
    parser = build_parser()
    args = parser.parse_args()

    if not (args.wa1 or args.wa2 or args.wa3 or args.all):
        parser.error("Informe ao menos uma flag de suíte: --wa1, --wa2, --wa3 ou --all.")

    suite_keys = ["wa1", "wa2", "wa3"] if args.all else [k for k in ("wa1", "wa2", "wa3") if getattr(args, k)]

    fluxwast = _resolve_fluxwast(args.fluxwast)
    if not fluxwast:
        print(
            "[ERRO] Executável interno 'bin/fluxwast.exe' não encontrado. Execute 'scripts\\build_tools.bat' primeiro.",
            file=sys.stderr,
        )
        return 1

    default_base_md, default_out_md = _default_md_pair(suite_keys, args.all)
    base_md: Path | None = default_base_md
    if args.no_md:
        out_md: Path | None = None
    elif args.out_md:
        out_md = _resolve_caller_path(args.out_md)
        base_md, _ = _numbered_md_pair(out_md)
    elif args.filter:
        out_md = None
        print(
            f"[*] Modo --filter ativo: '{default_out_md}' preservado sem alterações (use --out-md para salvar filtro).",
            flush=True,
        )
    else:
        out_md = default_out_md

    jobs = max(1, args.jobs)
    timeout_s = max(1, args.timeout)
    max_errors = max(1, args.max_errors)
    max_mem_bytes = max(0, args.max_mem_mb) * 1024 * 1024

    baseline_data: dict[tuple[str, str], dict[str, int | str]] = {}
    if base_md is not None and base_md.is_file():
        baseline_data = _parse_wast_md_baseline(base_md)

    extra_disabled = [] if args.include_legacy else _collect_disabled_legacy_entries(suite_keys, args.filter)
    all_items, by_suite_items = coletar_wast(suite_keys, args.filter, args.include_legacy)
    total_count = len(all_items)
    if total_count == 0:
        print("[AVISO] Nenhum arquivo .wast encontrado para os critérios selecionados.")
        return 1 if args.filter else 0

    started_at = datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    suite_headers = {k: (FILE_COL_WIDTH, 3) for k in suite_keys}
    suite_done_counts = {k: 0 for k in suite_keys}
    pending_by_idx: dict[int, WastResult] = {}
    committed_by_idx: dict[int, WastResult] = {}
    in_flight: dict[int, tuple[str, float]] = {}
    commit_cursor = 0
    active_suite_key: str | None = None
    state_lock = threading.Lock()
    stop_heartbeat = threading.Event()

    def _run_with_tracking(item: WastItem) -> WastResult:
        with state_lock:
            in_flight[item.global_idx] = (f"[WA-{item.was_ver}] {item.display_name}", time.monotonic())
        try:
            return avaliar_wast(fluxwast, item, timeout_s, args.no_roundtrip, max_errors, max_mem_bytes=max_mem_bytes)
        finally:
            with state_lock:
                in_flight.pop(item.global_idx, None)

    def _heartbeat_loop() -> None:
        while not stop_heartbeat.wait(10.0):
            with state_lock:
                if not in_flight:
                    continue
                now = time.monotonic()
                slow = [(nm, now - t0) for nm, t0 in in_flight.values() if now - t0 >= 10.0]
                if slow:
                    desc = ", ".join(f"{nm} ({el:.0f}s)" for nm, el in sorted(slow, key=lambda x: -x[1]))
                    print(f"[... aguardando: {desc}]", flush=True)

    hb_thread = threading.Thread(target=_heartbeat_loop, daemon=True)
    hb_thread.start()

    if out_md is not None:
        _atomic_write_text(
            out_md,
            render_markdown(
                suite_keys,
                by_suite_items,
                committed_by_idx,
                total_count,
                fluxwast,
                started_at,
                finished=False,
                extra_disabled=extra_disabled,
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
                    fluxwast,
                    started_at,
                    finished=False,
                    extra_disabled=extra_disabled,
                ),
            )

    print(f"[*] Executor WAST int. : {fluxwast}", flush=True)
    print(
        f"[*] Suítes: {', '.join(suite_keys)} | Total: {total_count} arquivo(s) .wast | Workers: {jobs} | Timeout: {timeout_s}s",
        flush=True,
    )

    interrupted = False
    try:
        if jobs <= 1 or total_count <= 1:
            for item in all_items:
                res = _run_with_tracking(item)
                with state_lock:
                    pending_by_idx[item.global_idx] = res
                    _commit_ready_locked()
        else:
            with ThreadPoolExecutor(max_workers=jobs) as pool:
                futs = {
                    pool.submit(_run_with_tracking, item): item
                    for item in all_items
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
        stop_heartbeat.set()
        hb_thread.join(timeout=1.0)
        if out_md is not None:
            final_md = render_markdown(
                suite_keys,
                by_suite_items,
                committed_by_idx,
                total_count,
                fluxwast,
                started_at,
                finished=not interrupted,
                baseline=baseline_data,
                base_md=base_md,
                out_md=out_md,
                extra_disabled=extra_disabled,
            )
            _atomic_write_text(out_md, final_md)

    ordered_results = [committed_by_idx[i] for i in sorted(committed_by_idx.keys())]
    _imprimir_resumo_console(ordered_results, out_md, base_md=base_md, extra_disabled=extra_disabled)
    if interrupted:
        return 130
    return 0 if all(r.all_ok for r in ordered_results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
