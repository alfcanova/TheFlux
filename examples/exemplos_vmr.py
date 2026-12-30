"""Executa artefatos `.fvmbc` de t_fvmbc/ via VM (`fluxc --target vmr`).

Uso:
  python examples/exemplos_vmr.py --ca
  python examples/exemplos_vmr.py --nr
  python examples/exemplos_vmr.py --sa
  python examples/exemplos_vmr.py --all --filter Arithmetic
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

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

import exemplos_in as ei

RAIZ = ei.RAIZ
FLUXC = ei.FLUXC
T_FVMBC = RAIZ / "t_fvmbc"


def main() -> int:
    ap = argparse.ArgumentParser(description="Executa .fvmbc de t_fvmbc/ com fluxc --target vmr.")
    ap.add_argument("--ca", action="store_true", help="Executa .fvmbc correspondentes a examples/Canon")
    ap.add_argument("--nr", action="store_true", help="Executa .fvmbc correspondentes a examples/NumericalRecipes")
    ap.add_argument("--sa", action="store_true", help="Executa .fvmbc correspondentes a examples/ScientificAlgorithms")
    ap.add_argument("--all", action="store_true", help="Executa .fvmbc de todas as suites")
    ap.add_argument("--filter", "-f", default=None, help="Filtra por substring no nome do arquivo")
    ap.add_argument("--timeout", type=int, default=120, help="Timeout em segundos por arquivo")
    args = ap.parse_args()

    if not FLUXC.is_file():
        print(f"[ERRO] Compilador nao encontrado: {FLUXC}")
        return 1

    flux_files = ei.coletar_flux(args)
    flux_by_stem = {p.stem: p for p in flux_files}
    has_suite_flag = args.ca or args.nr or args.sa or args.all

    if has_suite_flag:
        fvmbc_files = [T_FVMBC / f"{p.stem}.fvmbc" for p in flux_files if (T_FVMBC / f"{p.stem}.fvmbc").is_file()]
    else:
        for sdir in ei.SUITES.values():
            if sdir.is_dir():
                for p in sdir.rglob("*.flux"):
                    flux_by_stem.setdefault(p.stem, p)
        fvmbc_files = sorted(T_FVMBC.glob("*.fvmbc"))
        if args.filter:
            needle = args.filter.lower()
            fvmbc_files = [p for p in fvmbc_files if needle in p.name.lower()]

    env = dict(os.environ, FLUX_CI="1", PYTHONIOENCODING="utf-8")
    acertos = 0
    erros = 0
    nao_hab: list[tuple[str, str, str]] = []

    for path in fvmbc_files:
        nome = path.name
        src_flux = flux_by_stem.get(path.stem)
        dis = ei.check_disabled(src_flux, "vmr")
        if dis is not None:
            nao_hab.append((nome, dis[0], dis[1]))
            print(f"  {ei.cc.MD_DISABLED} DESAB {nome}: [{dis[0]}] {dis[1]}")
            continue
        stdin_input = ei.stdin_para(src_flux) if src_flux else ei.STDIN_MAP.get(nome, "")
        try:
            r = subprocess.run(
                [str(FLUXC), "--target", "vmr", str(path)],
                cwd=str(RAIZ),
                env=env,
                input=stdin_input,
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

    return ei.print_summary(acertos, erros, nao_hab)


if __name__ == "__main__":
    raise SystemExit(main())
