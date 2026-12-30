"""Executa exemplos .flux no interpretador AST (`fluxc --target in`).

Uso:
  python examples/exemplos_in.py --ca
  python examples/exemplos_in.py --nr
  python examples/exemplos_in.py --sa
  python examples/exemplos_in.py --all --filter Arithmetic
"""
from __future__ import annotations

import argparse
import os
import subprocess
import sys
from pathlib import Path

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8", line_buffering=True)

RAIZ = Path(__file__).resolve().parent.parent
EXAMPLES_DIR = RAIZ / "examples"
BIN_DIR = RAIZ / "bin"
FLUXC = BIN_DIR / "fluxc.exe"

if str(EXAMPLES_DIR) not in sys.path:
    sys.path.insert(0, str(EXAMPLES_DIR))

import compliance_common as cc

SUITES: dict[str, Path] = {
    "ca": EXAMPLES_DIR / "Canon",
    "nr": EXAMPLES_DIR / "NumericalRecipes",
    "sa": EXAMPLES_DIR / "ScientificAlgorithms",
}

STDIN_MAP: dict[str, str] = {
    "ExampleOfInput.flux": "Ana\n30\n9.99\ntrue\nA\n2+3i\n2026-08-28T12:00:00Z\n",
    "ExampleOfUseIoStdLib_IoInputContract.flux": "andre\nluiz\n",
}


def stdin_para(path: Path) -> str:
    meta = cc.load_example_meta(path)
    inputs = cc.extract_inputs_from_meta(meta)
    if inputs is not None:
        return "\n".join(inputs) + "\n"
    return STDIN_MAP.get(path.name, "")


def check_disabled(flux_path: Path | None, target_key: str) -> tuple[str, str] | None:
    if flux_path is None:
        return None
    meta = cc.load_example_meta(flux_path)
    return cc.check_target_disabled(meta, target_key, extra_bin_dirs=(BIN_DIR,))


def print_summary(acertos: int, erros: int, nao_hab: list[tuple[str, str, str]]) -> int:
    if nao_hab:
        print(f"\nNão habilitados ({cc.MD_DISABLED} {len(nao_hab)}):")
        for nome, cat, reason in nao_hab:
            print(f"  {cc.MD_DISABLED} {nome} [{cat}]: {reason}")
        print(f"\n{acertos} sucesso, {erros} falha(s), {len(nao_hab)} nao habilitado(s)")
    else:
        print(f"\n{acertos} sucesso, {erros} falha(s)")
    return 0 if erros == 0 else 1


def coletar_flux(args: argparse.Namespace) -> list[Path]:
    keys = ["ca", "nr", "sa"] if args.all else [k for k in ("ca", "nr", "sa") if getattr(args, k)]
    if not keys:
        keys = ["ca"]
    needle = args.filter.lower() if args.filter else None
    files: list[Path] = []
    for k in keys:
        sdir = SUITES[k]
        if not sdir.is_dir():
            continue
        found = sorted(p for p in sdir.rglob("*.flux") if p.is_file())
        if needle:
            found = [p for p in found if needle in p.name.lower()]
        files.extend(found)
    return files


def main() -> int:
    ap = argparse.ArgumentParser(description="Executa exemplos .flux com fluxc --target in.")
    ap.add_argument("--ca", action="store_true", help="Executa examples/Canon")
    ap.add_argument("--nr", action="store_true", help="Executa examples/NumericalRecipes")
    ap.add_argument("--sa", action="store_true", help="Executa examples/ScientificAlgorithms")
    ap.add_argument("--all", action="store_true", help="Executa todas as suites (--ca --nr --sa)")
    ap.add_argument("--filter", "-f", default=None, help="Filtra por substring no nome do arquivo")
    ap.add_argument("--timeout", type=int, default=120, help="Timeout em segundos por arquivo")
    args = ap.parse_args()

    if not FLUXC.is_file():
        print(f"[ERRO] Compilador nao encontrado: {FLUXC}")
        return 1

    flux_files = coletar_flux(args)
    env = dict(os.environ, FLUX_CI="1", PYTHONIOENCODING="utf-8")
    acertos = 0
    erros = 0
    nao_hab: list[tuple[str, str, str]] = []

    for path in flux_files:
        nome = path.name
        dis = check_disabled(path, "in")
        if dis is not None:
            nao_hab.append((nome, dis[0], dis[1]))
            print(f"  {cc.MD_DISABLED} DESAB {nome}: [{dis[0]}] {dis[1]}")
            continue
        try:
            r = subprocess.run(
                [str(FLUXC), "--target", "in", str(path)],
                cwd=str(RAIZ),
                env=env,
                input=stdin_para(path),
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=args.timeout,
            )
            if r.returncode == 0:
                acertos += 1
                if r.stdout.strip():
                    for linha in r.stdout.splitlines():
                        print(f"  | {linha}")
                print(f"  OK  {nome}")
            else:
                erros += 1
                msg = (r.stderr or r.stdout or f"rc={r.returncode}").strip().splitlines()[-1]
                print(f"FALHA  {nome}: {msg}")
        except subprocess.TimeoutExpired:
            erros += 1
            print(f"FALHA  {nome}: TIMEOUT ({args.timeout}s)")

    return print_summary(acertos, erros, nao_hab)


if __name__ == "__main__":
    raise SystemExit(main())
