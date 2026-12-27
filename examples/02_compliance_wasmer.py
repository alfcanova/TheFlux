"""Validador comparativo WebAssembly Interno vs. Externo (`compliance_wasmer.py`).

Confronta a execução das VMs WebAssembly internas do TheFlux (`Was1Vm`, `Was2Vm`,
`Was3Vm` via `bin/fluxwas.exe`) com os executores e validadores externos
instalados no sistema (`wasmer`, `node` V8+WASI e `wabt` `wat2wasm`/`wasm-validate`)
usando o interpretador AST (`in`) como referência.

Colunas da tabela:
    in | int/ext 1.0 | int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | result

Semântica das células com 2 ícones (✅✅ / ✅❌ / ❌✅ / ❌❌):
  - `int/ext X.0` (`1.0`, `2.0`, `3.0`):
      1º ícone (`int`): execução na VM interna TheFlux (`fluxwas run -s X.0`) == `in`
      2º ícone (`ext`): execução nos runtimes WASI externos disponíveis (`wasmer` + `node`) == `in`
  - `wabt 1.0/2.0`:
      1º ícone (`1.0`): montagem `.wat` + validação `.wasm` 1.0 via WABT (`wat2wasm` / `wasm-validate`)
      2º ícone (`2.0`): montagem `.wat` + validação `.wasm` 2.0 via WABT (`--enable-all`)

Uso:
  python examples/02_compliance_wasmer.py --ca --jobs 2
  python examples/02_compliance_wasmer.py --nr --jobs 2
  python examples/02_compliance_wasmer.py --sa --jobs 2
  python examples/02_compliance_wasmer.py --all --jobs 2
"""
from __future__ import annotations

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import dataclass
from datetime import datetime
import importlib
import os
from pathlib import Path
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

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

ca = importlib.import_module("01_compliance_all")
bc = ca

os.chdir(bc.RAIZ)

# Ambiente sanitizado sem chaves ocultas `=C:` / `=D:` do Windows que quebram o setup WASI do wasmer
_WASMER_DIR = bc.TMP_BASE / "wasmer_dir"
_WASMER_CACHE_DIR = bc.TMP_BASE / "wasmer_cache"
_WASMER_DIR.mkdir(parents=True, exist_ok=True)
_WASMER_CACHE_DIR.mkdir(parents=True, exist_ok=True)

CLEAN_EXT_ENV: dict[str, str] = {
    **{k: v for k, v in bc.ENV.items() if not k.startswith("=")},
    "WASMER_DIR": str(_WASMER_DIR),
    "WASMER_CACHE_DIR": str(_WASMER_CACHE_DIR),
}

SUB_CHECKS: tuple[str, ...] = (
    "in",
    "int_1.0",
    "ext_1.0",
    "int_2.0",
    "ext_2.0",
    "int_3.0",
    "ext_3.0",
    "wabt_1.0",
    "wabt_2.0",
    "wt_3.0",
)

SUB_LABELS: dict[str, str] = {
    "in": "IN (referência AST)",
    "int_1.0": "Wasm 1.0 — VM Interna TheFlux (Was1Vm)",
    "ext_1.0": "Wasm 1.0 — Executores Externos (wasmer + node)",
    "int_2.0": "Wasm 2.0 — VM Interna TheFlux (Was2Vm)",
    "ext_2.0": "Wasm 2.0 — Executores Externos (wasmer + node)",
    "int_3.0": "Wasm 3.0 — VM Interna TheFlux (Was3Vm)",
    "ext_3.0": "Wasm 3.0 — Executores Externos (wasmer + node)",
    "wabt_1.0": "WABT 1.0 — Validação Externa (wat2wasm + wasm-validate)",
    "wabt_2.0": "WABT 2.0 — Validação Externa (wat2wasm + wasm-validate)",
    "wt_3.0": "wasm-tools 3.0 — Validação Externa (parse .wat + validate .wasm)",
}

DISPLAY_COLS: tuple[str, ...] = (
    "in",
    "int/ext 1.0",
    "int/ext 2.0",
    "int/ext 3.0",
    "wabt 1.0/2.0",
    "wtools 3.0",
    "result",
)

MD_HEAD: dict[str, str] = {
    "in": "  in  ",
    "int/ext 1.0": "int/ext 1.0",
    "int/ext 2.0": "int/ext 2.0",
    "int/ext 3.0": "int/ext 3.0",
    "wabt 1.0/2.0": "wabt 1.0/2.0",
    "wtools 3.0": "wtools 3.0",
    "result": "result",
}

MD_SEP: dict[str, int] = {col: len(MD_HEAD[col]) for col in DISPLAY_COLS}

NODE_WASI_MJS = """import { readFileSync } from 'node:fs';
import { WASI } from 'node:wasi';
const wasi = new WASI({
  version: 'preview1',
  args: ['wasm'],
  env: { FLUX_CI: '1' },
  preopens: { '.': process.cwd() }
});
const wasm = await WebAssembly.compile(readFileSync(process.argv[2]));
const instance = await WebAssembly.instantiate(wasm, wasi.getImportObject());
wasi.start(instance);
"""


@dataclass(frozen=True)
class ExternalToolchain:
    wasmer: str | None
    node: str | None
    wat2wasm: str | None
    wasm_validate: str | None
    wasm_tools: str | None
    wasi_clang: str | None
    node_runner_mjs: Path


@dataclass
class WasmerItemResult:
    item: ca.ItemSpec
    sub_status: dict[str, bool]
    uses_flux_host: bool
    failures: list[ca.FailureDetail]
    elapsed_s: float

    def pair_status(self, k1: str, k2: str) -> tuple[bool, bool]:
        return (self.sub_status.get(k1, False), self.sub_status.get(k2, False))

    def col_ok(self, col: str) -> bool:
        if col == "in":
            return self.sub_status.get("in", False)
        if col == "int/ext 1.0":
            return self.sub_status.get("int_1.0", False) and self.sub_status.get("ext_1.0", False)
        if col == "int/ext 2.0":
            return self.sub_status.get("int_2.0", False) and self.sub_status.get("ext_2.0", False)
        if col == "int/ext 3.0":
            return self.sub_status.get("int_3.0", False) and self.sub_status.get("ext_3.0", False)
        if col == "wabt 1.0/2.0":
            return self.sub_status.get("wabt_1.0", False) and self.sub_status.get("wabt_2.0", False)
        if col == "wtools 3.0":
            return self.sub_status.get("wt_3.0", False)
        if col == "result":
            return self.all_ok
        return False

    @property
    def all_ok(self) -> bool:
        return all(self.sub_status.get(k, False) for k in SUB_CHECKS)


def discover_external_tools(run_tmp: Path) -> ExternalToolchain:
    wabt_dirs = bc._vendor_tool_dirs("wabt", "bin") + [
        Path(r"D:\Projetos\wabt-1.0.41\bin"),
        Path(r"C:\Program Files\WABT\bin"),
    ]
    node_dirs = [Path(r"C:\Program Files\nodejs")]
    wasmer_dirs = bc._vendor_tool_dirs("wasmer", "bin") + [Path.home() / ".wasmer" / "bin"]
    wasm_tools_dirs = bc._vendor_tool_dirs("wasm-tools")
    wasi_sdk_dirs = bc._vendor_tool_dirs("wasi-sdk", "bin")

    runner_mjs = run_tmp / "_node_wasi_runner.mjs"
    runner_mjs.write_text(NODE_WASI_MJS, encoding="utf-8")

    return ExternalToolchain(
        wasmer=bc._find_tool("wasmer", wasmer_dirs, prefer_extra=True),
        node=bc._find_tool("node", node_dirs),
        wat2wasm=bc._find_tool("wat2wasm", wabt_dirs, prefer_extra=True),
        wasm_validate=bc._find_tool("wasm-validate", wabt_dirs, prefer_extra=True),
        wasm_tools=bc._find_tool("wasm-tools", wasm_tools_dirs, prefer_extra=True),
        wasi_clang=bc._find_tool("wasm32-wasip1-clang", wasi_sdk_dirs, prefer_extra=True),
        node_runner_mjs=runner_mjs,
    )


def _default_md_pair(suite_keys: list[str], flag_all: bool) -> tuple[Path, Path]:
    suf = "ALL" if (flag_all or len(suite_keys) > 1) else suite_keys[0].upper()
    return (
        bc.STANDARTS_DIR / f"compliance_WASMER_{suf}00.md",
        bc.STANDARTS_DIR / f"compliance_WASMER_{suf}01.md",
    )


def _run_ext(
    cmd: list[str],
    *,
    timeout: int = 60,
    input_text: str = "",
) -> subprocess.CompletedProcess:
    try:
        return subprocess.run(
            cmd,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
            env=CLEAN_EXT_ENV,
            input=input_text,
            cwd=str(bc.RAIZ),
        )
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(cmd, -1, "", "timeout")
    except OSError as exc:
        return subprocess.CompletedProcess(cmd, -1, "", str(exc))


def _wasm_imports_flux_host(wasm_bytes: bytes) -> bool:
    return b"flux_host" in wasm_bytes


def _eval_static_error_wasmer(
    fluxc: str,
    item: ca.ItemSpec,
    expected_code: str,
    stdin_text: str,
    work_dir: Path,
    timeout: int,
) -> tuple[dict[str, bool], list[ca.FailureDetail]]:
    """Valida testes negativos estáticos `#L EXPECT_ERROR:`."""
    work_dir.mkdir(parents=True, exist_ok=True)
    sub_status: dict[str, bool] = {}
    failures: list[ca.FailureDetail] = []
    exp_msg = f"esperava [{expected_code}]"

    r_in = bc._run([fluxc, "--target", "in", str(item.path)], timeout=timeout, input_text=stdin_text, cwd=bc.RAIZ)
    ok_in, det_in = ca._match_expected_error(r_in, expected_code)
    sub_status["in"] = ok_in
    if not ok_in:
        failures.append(ca.FailureDetail(item.name, "in", "ERR_MISMATCH", exp_msg, det_in))

    for ver in ca.WAS_VERSIONS:
        vtag = ver.replace(".", "_")
        r_was = bc._run(
            [fluxc, "--no-run", "--target", f"was-{ver}", "-o", str(work_dir / f"e_was_{vtag}"), str(item.path)],
            timeout=timeout,
            input_text=stdin_text,
            cwd=bc.RAIZ,
        )
        ok_w, det_w = ca._match_expected_error(r_was, expected_code)
        sub_status[f"int_{ver}"] = ok_w
        sub_status[f"ext_{ver}"] = ok_w
        if not ok_w:
            failures.append(ca.FailureDetail(item.name, f"int_{ver}", "ERR_MISMATCH", exp_msg, det_w))

    for ver in ("1.0", "2.0", "3.0"):
        vtag = ver.replace(".", "_")
        key = f"wabt_{ver}" if ver != "3.0" else "wt_3.0"
        r_wat = bc._run(
            [fluxc, "--no-run", "--target", f"wat-{ver}", "-o", str(work_dir / f"e_wat_{vtag}"), str(item.path)],
            timeout=timeout,
            input_text=stdin_text,
            cwd=bc.RAIZ,
        )
        ok_wt, det_wt = ca._match_expected_error(r_wat, expected_code)
        sub_status[key] = ok_wt
        if not ok_wt:
            failures.append(ca.FailureDetail(item.name, key, "ERR_MISMATCH", exp_msg, det_wt))

    return sub_status, failures


def _eval_positive_wasmer(
    fluxc: str,
    fluxwas: str,
    ext: ExternalToolchain,
    item: ca.ItemSpec,
    stdin_text: str,
    work_dir: Path,
    timeout: int,
) -> tuple[dict[str, bool], bool, list[ca.FailureDetail]]:
    """Compara execução interna vs. executores/validadores externos contra `in`."""
    work_dir.mkdir(parents=True, exist_ok=True)
    sub_status: dict[str, bool] = {}
    failures: list[ca.FailureDetail] = []
    uses_flux_host = False
    stem = item.path.stem

    ca._reset_stateful_artifacts(item.name)
    r_in = bc._run([fluxc, "--target", "in", str(item.path)], timeout=timeout, input_text=stdin_text, cwd=bc.RAIZ)
    ok_in = (r_in.returncode == 0) and (r_in.stdout is not None)
    ref_raw = r_in.stdout if ok_in else None
    ref_norm = bc.normalizar_saida(ref_raw.rstrip()) if ok_in and ref_raw is not None else None
    sub_status["in"] = ok_in
    if not ok_in:
        kind_in = "TIMEOUT" if ca._is_timeout(r_in) else "IN_FAIL"
        failures.append(ca.FailureDetail(item.name, "in", kind_in, None, ca._combined_msg(r_in)))

    wasm_paths: dict[str, Path | None] = {}
    for ver in ca.WAS_VERSIONS:
        vtag = ver.replace(".", "_")
        int_key = f"int_{ver}"
        ext_key = f"ext_{ver}"
        was_base = work_dir / f"{stem}_was_{vtag}"
        wasm_path = Path(str(was_base) + ".wasm")

        r_comp = bc._run(
            [fluxc, "--no-run", "--target", f"was-{ver}", "-o", str(was_base), str(item.path)],
            timeout=timeout,
            cwd=bc.RAIZ,
        )
        comp_ok = (r_comp.returncode == 0) and wasm_path.is_file() and wasm_path.stat().st_size > 0
        if not comp_ok:
            wasm_paths[ver] = None
            sub_status[int_key] = False
            sub_status[ext_key] = False
            k_c = "TIMEOUT" if ca._is_timeout(r_comp) else "COMP_WAS_FAIL"
            failures.append(ca.FailureDetail(item.name, int_key, k_c, ref_raw, ca._combined_msg(r_comp)))
            failures.append(ca.FailureDetail(item.name, ext_key, "NO_WASM", ref_raw, "compilação .wasm falhou"))
            continue

        wasm_paths[ver] = wasm_path
        has_host = _wasm_imports_flux_host(wasm_path.read_bytes())
        if has_host:
            uses_flux_host = True

        # 1º ícone: VM interna TheFlux (`fluxwas run -s X.0`)
        ca._reset_stateful_artifacts(item.name)
        r_int = bc._run(
            [fluxwas, "run", "-s", ver, str(wasm_path)],
            timeout=timeout,
            input_text=stdin_text,
            cwd=bc.RAIZ,
        )
        if ca._is_timeout(r_int):
            sub_status[int_key] = False
            failures.append(ca.FailureDetail(item.name, int_key, "TIMEOUT", ref_raw, "TIMEOUT"))
        elif r_int.returncode != 0:
            sub_status[int_key] = False
            failures.append(ca.FailureDetail(item.name, int_key, "INT_EXEC_FAIL", ref_raw, ca._combined_msg(r_int)))
        else:
            sub_status[int_key] = ca._compare_stdout(
                item.name, int_key, r_int.stdout or "", ref_raw, ref_norm, failures
            )

        # 2º ícone: Executores externos disponíveis (`wasmer` e `node`)
        if not ext.wasmer and not ext.node:
            sub_status[ext_key] = False
            failures.append(
                ca.FailureDetail(item.name, ext_key, "NO_EXT_RUNTIME", ref_raw, "nem wasmer nem node encontrados")
            )
            continue

        ext_all_ok = True
        wasmer_host_unsupported = False
        if ext.wasmer:
            ca._reset_stateful_artifacts(item.name)
            r_wmr = _run_ext(
                [ext.wasmer, "run", "--env", "FLUX_CI=1", str(wasm_path)],
                timeout=timeout,
                input_text=stdin_text,
            )
            if ca._is_timeout(r_wmr):
                ext_all_ok = False
                failures.append(ca.FailureDetail(item.name, ext_key, "WASMER_TIMEOUT", ref_raw, "wasmer TIMEOUT"))
            elif r_wmr.returncode != 0:
                ext_all_ok = False
                full_w = f"{r_wmr.stderr or ''}\n{r_wmr.stdout or ''}"
                msg_w = ca._combined_msg(r_wmr)
                if has_host and "flux_host" in full_w:
                    wasmer_host_unsupported = True
                    kind_w = "HOST_ABI_UNSUPPORTED"
                else:
                    kind_w = "WASMER_EXEC_FAIL"
                failures.append(ca.FailureDetail(item.name, ext_key, kind_w, ref_raw, f"[wasmer] {msg_w}"))
            elif not ca._compare_stdout(item.name, f"{ext_key}:wasmer", r_wmr.stdout or "", ref_raw, ref_norm, failures):
                ext_all_ok = False

        if ext.node:
            ca._reset_stateful_artifacts(item.name)
            r_nod = _run_ext(
                [ext.node, "--no-warnings", str(ext.node_runner_mjs), str(wasm_path)],
                timeout=timeout,
                input_text=stdin_text,
            )
            if ca._is_timeout(r_nod):
                ext_all_ok = False
                failures.append(ca.FailureDetail(item.name, ext_key, "NODE_TIMEOUT", ref_raw, "node TIMEOUT"))
            elif r_nod.returncode != 0:
                ext_all_ok = False
                full_n = f"{r_nod.stderr or ''}\n{r_nod.stdout or ''}"
                err_lines_n = [
                    ln.strip()
                    for ln in full_n.splitlines()
                    if any(tok in ln for tok in ("Error:", "TypeError:", "LinkError:", "RuntimeError:"))
                ]
                msg_n = bc._one_line(err_lines_n[0], 140) if err_lines_n else ca._combined_msg(r_nod)
                node_host_unsupported = has_host and "flux_host" in full_n
                if not (node_host_unsupported and wasmer_host_unsupported):
                    kind_n = "HOST_ABI_UNSUPPORTED" if node_host_unsupported else "NODE_EXEC_FAIL"
                    failures.append(ca.FailureDetail(item.name, ext_key, kind_n, ref_raw, f"[node] {msg_n}"))
            elif not ca._compare_stdout(item.name, f"{ext_key}:node", r_nod.stdout or "", ref_raw, ref_norm, failures):
                ext_all_ok = False

        sub_status[ext_key] = ext_all_ok

    # Validação externa WABT (`wat2wasm` + `wasm-validate`) para 1.0 e 2.0
    for ver in ("1.0", "2.0"):
        wkey = f"wabt_{ver}"
        vtag = ver.replace(".", "_")
        if not ext.wat2wasm and not ext.wasm_validate:
            sub_status[wkey] = False
            failures.append(ca.FailureDetail(item.name, wkey, "NO_WABT", None, "wat2wasm/wasm-validate ausentes"))
            continue

        extra_flags = ["--enable-all"] if ver == "2.0" else []
        wat_base = work_dir / f"{stem}_wat_{vtag}"
        wat_path = Path(str(wat_base) + ".wat")
        r_wat = bc._run(
            [fluxc, "--no-run", "--target", f"wat-{ver}", "-o", str(wat_base), str(item.path)],
            timeout=timeout,
            cwd=bc.RAIZ,
        )
        if r_wat.returncode != 0 or not wat_path.is_file():
            sub_status[wkey] = False
            failures.append(ca.FailureDetail(item.name, wkey, "COMP_WAT_FAIL", None, ca._combined_msg(r_wat)))
            continue

        ok_wabt = True
        if ext.wat2wasm:
            wabt_out = work_dir / f"{stem}_wabt_{vtag}.wasm"
            r_w2w = _run_ext([ext.wat2wasm, *extra_flags, str(wat_path), "-o", str(wabt_out)], timeout=timeout)
            if r_w2w.returncode != 0:
                ok_wabt = False
                failures.append(ca.FailureDetail(item.name, wkey, "WABT_WAT2WASM_FAIL", None, ca._combined_msg(r_w2w)))

        wasm_p = wasm_paths.get(ver)
        if ok_wabt and ext.wasm_validate and wasm_p is not None and wasm_p.is_file():
            r_wv = _run_ext([ext.wasm_validate, *extra_flags, str(wasm_p)], timeout=timeout)
            if r_wv.returncode != 0:
                ok_wabt = False
                failures.append(ca.FailureDetail(item.name, wkey, "WABT_VALIDATE_FAIL", None, ca._combined_msg(r_wv)))

        sub_status[wkey] = ok_wabt

    # Validação externa wasm-tools (`parse` + `validate --features all`) para 3.0
    if not ext.wasm_tools:
        sub_status["wt_3.0"] = False
        failures.append(ca.FailureDetail(item.name, "wt_3.0", "NO_WASM_TOOLS", None, "wasm-tools ausente"))
    else:
        wat3_base = work_dir / f"{stem}_wat_3_0"
        wat3_path = Path(str(wat3_base) + ".wat")
        r_wat3 = bc._run(
            [fluxc, "--no-run", "--target", "wat-3.0", "-o", str(wat3_base), str(item.path)],
            timeout=timeout,
            cwd=bc.RAIZ,
        )
        if r_wat3.returncode != 0 or not wat3_path.is_file():
            sub_status["wt_3.0"] = False
            failures.append(ca.FailureDetail(item.name, "wt_3.0", "COMP_WAT_FAIL", None, ca._combined_msg(r_wat3)))
        else:
            ok_wt3 = True
            wt_out = work_dir / f"{stem}_wtools_3_0.wasm"
            r_wtp = _run_ext([ext.wasm_tools, "parse", str(wat3_path), "-o", str(wt_out)], timeout=timeout)
            if r_wtp.returncode != 0 or not wt_out.is_file():
                ok_wt3 = False
                failures.append(
                    ca.FailureDetail(item.name, "wt_3.0", "WTOOLS_PARSE_FAIL", None, ca._combined_msg(r_wtp))
                )
            else:
                r_wtv1 = _run_ext([ext.wasm_tools, "validate", "--features", "all", str(wt_out)], timeout=timeout)
                if r_wtv1.returncode != 0:
                    ok_wt3 = False
                    failures.append(
                        ca.FailureDetail(item.name, "wt_3.0", "WTOOLS_VALIDATE_WAT_FAIL", None, ca._combined_msg(r_wtv1))
                    )
            wasm3_p = wasm_paths.get("3.0")
            if ok_wt3 and wasm3_p is not None and wasm3_p.is_file():
                r_wtv2 = _run_ext([ext.wasm_tools, "validate", "--features", "all", str(wasm3_p)], timeout=timeout)
                if r_wtv2.returncode != 0:
                    ok_wt3 = False
                    failures.append(
                        ca.FailureDetail(item.name, "wt_3.0", "WTOOLS_VALIDATE_WAS_FAIL", None, ca._combined_msg(r_wtv2))
                    )
            sub_status["wt_3.0"] = ok_wt3

    ca._reset_stateful_artifacts(item.name)
    return sub_status, uses_flux_host, failures


def avaliar_item_wasmer(
    fluxc: str,
    fluxwas: str,
    ext: ExternalToolchain,
    item: ca.ItemSpec,
    run_tmp: Path,
    timeout: int,
) -> WasmerItemResult:
    t0 = time.monotonic()
    work_dir = run_tmp / f"m_{item.global_idx:05d}"
    stdin_text = bc.stdin_para(item.path)
    expected_code = bc.obter_erro_esperado(item.path)

    def _run_inner() -> tuple[dict[str, bool], bool, list[ca.FailureDetail]]:
        if expected_code:
            st, fl = _eval_static_error_wasmer(fluxc, item, expected_code, stdin_text, work_dir, timeout)
            return st, False, fl
        return _eval_positive_wasmer(fluxc, fluxwas, ext, item, stdin_text, work_dir, timeout)

    try:
        if bc._needs_serial(item.name):
            with bc._SHARED_IO_LOCK:
                sub_status, uses_host, failures = _run_inner()
        else:
            sub_status, uses_host, failures = _run_inner()
    finally:
        if work_dir.exists():
            shutil.rmtree(work_dir, ignore_errors=True)

    return WasmerItemResult(
        item=item,
        sub_status=sub_status,
        uses_flux_host=uses_host,
        failures=failures,
        elapsed_s=time.monotonic() - t0,
    )


def _md_cell(res: WasmerItemResult, col: str) -> str:
    if col == "in":
        return f"  {ca._icon1(res.sub_status.get('in', False))}   "
    if col == "int/ext 1.0":
        return f"   {ca._icon2(*res.pair_status('int_1.0', 'ext_1.0'))}    "
    if col == "int/ext 2.0":
        return f"   {ca._icon2(*res.pair_status('int_2.0', 'ext_2.0'))}    "
    if col == "int/ext 3.0":
        return f"   {ca._icon2(*res.pair_status('int_3.0', 'ext_3.0'))}    "
    if col == "wabt 1.0/2.0":
        return f"    {ca._icon2(*res.pair_status('wabt_1.0', 'wabt_2.0'))}    "
    if col == "wtools 3.0":
        return f"    {ca._icon1(res.sub_status.get('wt_3.0', False))}    "
    return f"  {ca._icon1(res.all_ok)}   "


def _md_header(col_width: int) -> list[str]:
    hdr = "| " + "arquivo".ljust(col_width) + " | " + " | ".join(MD_HEAD[c] for c in DISPLAY_COLS) + " |"
    sep = "| " + "-" * col_width + " | " + " | ".join("-" * MD_SEP[c] for c in DISPLAY_COLS) + " |"
    return [hdr, sep]


def _md_row(name: str, res: WasmerItemResult, col_width: int) -> str:
    cells = [name.ljust(col_width), *(_md_cell(res, c) for c in DISPLAY_COLS)]
    return "| " + " | ".join(cells) + " |"


def _append_summary_md(lines: list[str], items_res: list[WasmerItemResult], heading: str = "") -> None:
    total = len(items_res)
    if total == 0:
        return
    if heading:
        lines.append(f"### {heading}")
        lines.append("")

    pure_res = [r for r in items_res if not r.uses_flux_host]
    host_res = [r for r in items_res if r.uses_flux_host]
    lines.append(
        f"- **Perfil dos Módulos**: `{len(pure_res)}` módulos WASI puros | `{len(host_res)}` módulos com import host `flux_host.call`"
    )
    lines.append("")

    lines.append("| Verificação | Total Geral | Apenas WASI Puros |")
    lines.append("| :--- | ---: | ---: |")
    n_pure = len(pure_res)
    for sk in SUB_CHECKS:
        ok_all = sum(1 for r in items_res if r.sub_status.get(sk, False))
        ok_pure = sum(1 for r in pure_res if r.sub_status.get(sk, False))
        ic_all = ca._icon1(ok_all == total)
        ic_pure = ca._icon1(ok_pure == n_pure) if n_pure > 0 else "—"
        pure_str = f"{ic_pure} `{ok_pure}/{n_pure}`" if n_pure > 0 else "—"
        lines.append(f"| {SUB_LABELS[sk]} | {ic_all} `{ok_all}/{total}` | {pure_str} |")
    lines.append("")

    kind_counts = Counter(fd.kind for r in items_res for fd in r.failures)
    if kind_counts:
        lines.append("#### Categorias de Divergências / Evidências")
        lines.append("")
        lines.append("| Categoria | Ocorrências |")
        lines.append("| :--- | ---: |")
        for kind, cnt in sorted(kind_counts.items(), key=lambda kv: (-kv[1], kv[0])):
            lines.append(f"| `{kind}` | {cnt} |")
        lines.append("")


def render_markdown(
    suite_keys: list[str],
    by_suite_items: dict[str, list[ca.ItemSpec]],
    committed_by_idx: dict[int, WasmerItemResult],
    total_count: int,
    fluxwas_path: str,
    ext: ExternalToolchain,
    started_at: str,
    finished: bool,
    baseline: dict[tuple[str, str], dict[str, bool]] | None = None,
    base_md: Path | None = None,
    out_md: Path | None = None,
) -> str:
    done_count = len(committed_by_idx)
    status_lbl = (
        f"Concluído ({done_count}/{total_count} arquivos)"
        if finished
        else f"Em execução em tempo real ({done_count}/{total_count} arquivos processados)"
    )
    suites_str = ", ".join(ca.SUITES[k].source_desc for k in suite_keys)
    ext_desc = (
        f"wasmer=`{ext.wasmer or 'ausente'}` | node=`{ext.node or 'ausente'}` | "
        f"wat2wasm=`{ext.wat2wasm or 'ausente'}` | wasm-validate=`{ext.wasm_validate or 'ausente'}` | "
        f"wasm-tools=`{ext.wasm_tools or 'ausente'}`"
    )
    lines: list[str] = [
        "# 📊 Comparativo WebAssembly Interno vs. Executores Externos (`compliance_wasmer.py`)",
        "",
        f"> **Status**: {status_lbl} | **Atualizado em**: `{datetime.now().strftime('%Y-%m-%d %H:%M:%S')}` (início `{started_at}`)",
        f"> **Suítes**: {suites_str}",
        f"> **VM Interna**: `{fluxwas_path}`",
        f"> **Validadores/Executores Externos**: {ext_desc}",
        "> **Colunas**: `in` | `int/ext 1.0`, `2.0`, `3.0` (1º VM interna TheFlux, 2º `wasmer` + `node` WASI) | `wabt 1.0/2.0` (1º WABT 1.0, 2º WABT 2.0) | `result`",
        "",
    ]

    all_committed: list[WasmerItemResult] = []
    for key in suite_keys:
        spec = ca.SUITES[key]
        suite_items = by_suite_items.get(key, [])
        suite_res = [committed_by_idx[it.global_idx] for it in suite_items if it.global_idx in committed_by_idx]
        all_committed.extend(suite_res)

        lines.append(f"## 📦 Suíte {key.upper()}: {spec.title} ({len(suite_res)}/{len(suite_items)})")
        lines.append("")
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
                lines.append("### 🧪 Testes de Diagnósticos e Erros (Negativos)")
                lines.append("")
                lines.extend(_md_header(col_w))
                for r in err_res:
                    lines.append(_md_row(r.item.name, r, col_w))
                lines.append("")
        else:
            grouped_rows: dict[str, list[WasmerItemResult]] = {}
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
            _append_summary_md(lines, suite_res, heading=f"Relatório Sintético — {spec.title}")

    lines.append("## 📈 Relatório Sintético Consolidado (Interno vs. Externo)")
    lines.append("")
    if all_committed:
        _append_summary_md(lines, all_committed)

    if finished and all_committed and base_md is not None and out_md is not None:
        ca.append_suite_regression_md(lines, all_committed, baseline or {}, base_md, out_md, DISPLAY_COLS)

    all_failures = [(r.item.suite_key.upper(), fd) for r in all_committed for fd in r.failures]
    lines.append(f"## 🔍 Detalhamento de Erros e Evidências ({len(all_failures)} ocorrência(s))")
    lines.append("")
    if not all_failures:
        lines.append("Nenhuma divergência detectada entre executores internos e externos.")
        lines.append("")
    else:
        for idx_f, (sk, fd) in enumerate(all_failures, 1):
            lbl = SUB_LABELS.get(fd.sub_col, fd.sub_col)
            if fd.kind == "OUT_DIFF" and fd.ref is not None and fd.detail is not None:
                ref_n = bc.normalizar_saida(fd.ref.rstrip()) or ""
                out_n = bc.normalizar_saida(fd.detail.rstrip()) or ""
                lines.append(
                    f"{idx_f}. **[{sk}] `{fd.name}`** (`{lbl}`): `OUT_DIFF` — {bc._first_diff_preview(ref_n, out_n)}"
                )
            else:
                lines.append(f"{idx_f}. **[{sk}] `{fd.name}`** (`{lbl}`): `{fd.kind}` — `{fd.detail or 'sem saída'}`")
        lines.append("")

    host_abi_files = sorted(
        {
            (r.item.suite_key.upper(), r.item.name)
            for r in all_committed
            if any(fd.kind == "HOST_ABI_UNSUPPORTED" for fd in r.failures)
        }
    )
    if host_abi_files:
        lines.append("## ℹ️ Ressalva Arquitetural — `HOST_ABI_UNSUPPORTED` (`\"flux_host\".\"call\"`)")
        lines.append("")
        lines.append(
            f"> [!NOTE]\n"
            f"> Os **{len(host_abi_files)} arquivo(s)** listados abaixo dependem do import proprietário "
            f"`\"flux_host\".\"call\"` (DB, GUI, GFX, Net, Thread, OS/Process, Archive, FileSignature e I/O nativo), "
            f"que não faz parte da especificação WASI padrão (`wasi_snapshot_preview1`) de executores externos "
            f"standalone (`wasmer`, `node`). Por isso, **não representam falhas de conformidade Wasm/WASI**: "
            f"sua validação de formato/especificação (`WABT 1.0/2.0` e `wasm-tools 3.0`) e sua execução "
            f"completa com bridge nativo (`fluxwas.exe`) são certificadas pelo script **`examples/01_compliance_all.py`**."
        )
        lines.append("")
        for sk, fname in host_abi_files:
            lines.append(f"- **[{sk}]** `{fname}`")
        lines.append("")

    return "\n".join(lines).rstrip() + "\n"


def _imprimir_cabecalho_suite(spec: ca.SuiteSpec, items: list[ca.ItemSpec]) -> tuple[int, int]:
    total = len(items)
    name_w = max([len("arquivo"), 28] + [len(it.name) for it in items])
    w_tot = max(3, len(str(total)))
    prog_col = "progresso".ljust(w_tot * 2 + 3)
    hdr = (
        f"{prog_col} | {'arquivo'.ljust(name_w)} | in | int/ext 1.0 | "
        f"int/ext 2.0 | int/ext 3.0 | wabt 1.0/2.0 | wtools 3.0 | result"
    )
    print(f"\n[*] Suíte {spec.key.upper()}: {spec.title} ({total} arquivo(s))", flush=True)
    print(hdr, flush=True)
    print("-" * len(hdr), flush=True)
    return name_w, w_tot


def _imprimir_linha_console(
    suite_done: int,
    suite_total: int,
    res: WasmerItemResult,
    name_w: int,
    w_tot: int,
) -> None:
    c_in = ca._icon1(res.sub_status.get("in", False))
    c_1 = f"   {ca._icon2(*res.pair_status('int_1.0', 'ext_1.0'))}    "
    c_2 = f"   {ca._icon2(*res.pair_status('int_2.0', 'ext_2.0'))}    "
    c_3 = f"   {ca._icon2(*res.pair_status('int_3.0', 'ext_3.0'))}    "
    c_wb = f"    {ca._icon2(*res.pair_status('wabt_1.0', 'wabt_2.0'))}    "
    c_wt = f"    {ca._icon1(res.sub_status.get('wt_3.0', False))}    "
    c_rs = f"  {ca._icon1(res.all_ok)}   "
    print(
        f"[{suite_done:>{w_tot}}/{suite_total:>{w_tot}}] | {res.item.name.ljust(name_w)} | "
        f"{c_in} | {c_1} | {c_2} | {c_3} | {c_wb} | {c_wt} | {c_rs}",
        flush=True,
    )


def _imprimir_resumo_console(
    results: list[WasmerItemResult],
    md_path: Path | None,
    base_md: Path | None = None,
) -> None:
    print()
    print("=" * 86)
    print("RELATÓRIO SINTÉTICO — COMPLIANCE WASMER (VMs INTERNAS vs. EXECUTORES EXTERNOS)")
    print("=" * 86)
    total = len(results)
    if total == 0:
        print("Nenhum arquivo executado.")
        return

    pure_res = [r for r in results if not r.uses_flux_host]
    host_res = [r for r in results if r.uses_flux_host]
    print(f"Perfil: {len(pure_res)} módulos WASI puros | {len(host_res)} módulos com import 'flux_host.call'\n")

    for sk in SUB_CHECKS:
        ok_all = sum(1 for r in results if r.sub_status.get(sk, False))
        ok_pure = sum(1 for r in pure_res if r.sub_status.get(sk, False))
        ic = ca._icon1(ok_all == total)
        pure_note = f"  [WASI puros: {ok_pure}/{len(pure_res)}]" if pure_res else ""
        print(f"  {SUB_LABELS[sk]:<55}: {ic} {ok_all:>4}/{total:<4}{pure_note}")

    kind_counts = Counter(fd.kind for r in results for fd in r.failures)
    if kind_counts:
        print("\nCategorias de Evidências:")
        for kind, cnt in sorted(kind_counts.items(), key=lambda kv: (-kv[1], kv[0])):
            print(f"  {kind:<24}: {cnt}")

    print("-" * 86)
    if md_path is not None:
        print(f"Relatório gravado (Atual 01) : {md_path}")
    if base_md is not None:
        print(f"Baseline fixa     (Ref   00) : {base_md}")

    all_failures = [fd for r in results for fd in r.failures]
    if all_failures:
        print(f"\nERROS DETALHADOS ({len(all_failures)} ocorrência(s)):")
        for fd in all_failures:
            print(f"  - {fd.name} [{fd.sub_col}] {fd.kind}: {fd.detail or 'sem saída'}")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Comparativo WebAssembly: VMs internas TheFlux vs. executores/validadores externos (wasmer, node, wabt)."
    )
    parser.add_argument("--ca", action="store_true", help="Executa examples/Canon")
    parser.add_argument("--nr", action="store_true", help="Executa examples/NumericalRecipes")
    parser.add_argument("--sa", action="store_true", help="Executa examples/ScientificAlgorithms")
    parser.add_argument(
        "--all",
        action="store_true",
        help="Executa todas as suítes (--ca, --nr e --sa) gravando em compliance_WASMER_ALL.md",
    )
    parser.add_argument("--filter", "-f", type=str, default=None, help="Filtra arquivos por substring")
    parser.add_argument("--jobs", "-j", type=int, default=2, help="Número de workers paralelos (padrão: 2)")
    parser.add_argument("--timeout", type=int, default=120, help="Timeout em segundos por subprocesso (padrão: 120)")
    parser.add_argument("--fluxc", type=str, default=None, help="Caminho alternativo para bin/fluxc.exe")
    parser.add_argument("--fluxwas", type=str, default=None, help="Caminho alternativo para bin/fluxwas.exe")
    parser.add_argument("--out-md", type=str, default=None, help="Caminho customizado do Markdown de saída")
    parser.add_argument("--no-md", action="store_true", help="Não grava relatório Markdown em disco")
    return parser


def main() -> int:
    parser = build_parser()
    args = parser.parse_args()

    if not (args.ca or args.nr or args.sa or args.all):
        parser.error("Informe ao menos uma flag de suíte: --ca, --nr, --sa ou --all.")

    suite_keys = ["ca", "nr", "sa"] if args.all else [k for k in ("ca", "nr", "sa") if getattr(args, k)]

    fluxc = ca._resolve_internal_tool(args.fluxc, "fluxc")
    fluxwas = ca._resolve_internal_tool(args.fluxwas, "fluxwas")
    if not fluxc or not fluxwas:
        print("[ERRO] Binários internos 'fluxc'/'fluxwas' não encontrados em bin/.", file=sys.stderr)
        return 1

    default_base_md, default_out_md = _default_md_pair(suite_keys, args.all)
    if args.no_md:
        base_md: Path | None = None
        out_md: Path | None = None
    elif args.out_md:
        base_md, out_md = ca._numbered_md_pair(ca._resolve_caller_path(args.out_md))
    elif args.filter:
        base_md = None
        out_md = None
        print(f"[*] Modo --filter ativo: '{default_out_md}' preservado sem alterações.", flush=True)
    else:
        base_md = default_base_md
        out_md = default_out_md

    baseline = ca.parse_suite_md_baseline(base_md, DISPLAY_COLS) if (base_md is not None and out_md is not None) else {}

    jobs = max(1, args.jobs)
    timeout = max(1, args.timeout)

    all_items, by_suite_items = ca.coletar_itens(suite_keys, args.filter)
    total_count = len(all_items)
    if total_count == 0:
        print("[AVISO] Nenhum arquivo .flux encontrado para os critérios selecionados.")
        return 1 if args.filter else 0

    started_at = datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    bc.TMP_BASE.mkdir(parents=True, exist_ok=True)
    run_tmp = Path(tempfile.mkdtemp(prefix="cmp_wmr_", dir=str(bc.TMP_BASE)))
    bc.garantir_fixture_io()
    ext = discover_external_tools(run_tmp)

    print(f"[*] VM Interna TheFlux : {fluxwas}", flush=True)
    print(
        f"[*] Externos detectados: wasmer={ext.wasmer or 'N/A'} | node={ext.node or 'N/A'} | wat2wasm={ext.wat2wasm or 'N/A'}",
        flush=True,
    )
    print(
        f"[*] Suítes: {', '.join(suite_keys)} | Total: {total_count} arquivo(s) | Workers: {jobs} | Timeout: {timeout}s",
        flush=True,
    )

    suite_headers = {k: (0, 0) for k in suite_keys}
    suite_done_counts = {k: 0 for k in suite_keys}
    pending_by_idx: dict[int, WasmerItemResult] = {}
    committed_by_idx: dict[int, WasmerItemResult] = {}
    commit_cursor = 0
    active_suite_key: str | None = None
    state_lock = threading.Lock()

    if out_md is not None:
        ca._atomic_write_text(
            out_md,
            render_markdown(
                suite_keys, by_suite_items, committed_by_idx, total_count, fluxwas, ext, started_at, finished=False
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
                suite_headers[sk] = _imprimir_cabecalho_suite(ca.SUITES[sk], by_suite_items[sk])
            suite_done_counts[sk] += 1
            name_w, w_tot = suite_headers[sk]
            _imprimir_linha_console(suite_done_counts[sk], len(by_suite_items[sk]), res, name_w, w_tot)
            committed_by_idx[commit_cursor] = res
            commit_cursor += 1
            advanced = True

        if advanced and out_md is not None:
            ca._atomic_write_text(
                out_md,
                render_markdown(
                    suite_keys,
                    by_suite_items,
                    committed_by_idx,
                    total_count,
                    fluxwas,
                    ext,
                    started_at,
                    finished=False,
                ),
            )

    interrupted = False
    try:
        if jobs <= 1 or total_count <= 1:
            for item in all_items:
                res = avaliar_item_wasmer(fluxc, fluxwas, ext, item, run_tmp, timeout)
                with state_lock:
                    pending_by_idx[item.global_idx] = res
                    _commit_ready_locked()
        else:
            with ThreadPoolExecutor(max_workers=jobs) as pool:
                futs = {
                    pool.submit(avaliar_item_wasmer, fluxc, fluxwas, ext, item, run_tmp, timeout): item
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
        bc.limpar_t(run_tmp)
        if out_md is not None:
            ca._atomic_write_text(
                out_md,
                render_markdown(
                    suite_keys,
                    by_suite_items,
                    committed_by_idx,
                    total_count,
                    fluxwas,
                    ext,
                    started_at,
                    finished=not interrupted,
                    baseline=baseline,
                    base_md=base_md,
                    out_md=out_md,
                ),
            )

    ordered_results = [committed_by_idx[i] for i in sorted(committed_by_idx.keys())]
    _imprimir_resumo_console(ordered_results, out_md, base_md)
    if interrupted:
        return 130
    return 0 if all(r.all_ok for r in ordered_results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
