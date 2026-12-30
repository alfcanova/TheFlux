"""Compila exemplos .flux para nativo LLVM (`fluxc --target llvm`) em t_llvm/ e executa.

Uso:
  python examples/exemplos_lv.py --ca
  python examples/exemplos_lv.py --nr
  python examples/exemplos_lv.py --sa
  python examples/exemplos_lv.py --all --filter Arithmetic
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
T_LLVM = RAIZ / "t_llvm"


def main() -> int:
    ap = argparse.ArgumentParser(description="Compila e executa exemplos .flux via backend LLVM.")
    ap.add_argument("--ca", action="store_true", help="Executa examples/Canon")
    ap.add_argument("--nr", action="store_true", help="Executa examples/NumericalRecipes")
    ap.add_argument("--sa", action="store_true", help="Executa examples/ScientificAlgorithms")
    ap.add_argument("--all", action="store_true", help="Executa todas as suites (--ca --nr --sa)")
    ap.add_argument("--filter", "-f", default=None, help="Filtra por substring no nome do arquivo")
    ap.add_argument("--timeout", type=int, default=120, help="Timeout em segundos por etapa")
    args = ap.parse_args()

    if not FLUXC.is_file():
        print(f"[ERRO] Compilador nao encontrado: {FLUXC}")
        return 1

    T_LLVM.mkdir(parents=True, exist_ok=True)
    flux_files = ei.coletar_flux(args)
    env = dict(os.environ, FLUX_CI="1", PYTHONIOENCODING="utf-8")
    acertos = 0
    erros = 0
    nao_hab: list[tuple[str, str, str]] = []

    for flux_path in flux_files:
        nome = flux_path.name
        dis = ei.check_disabled(flux_path, "llvm")
        if dis is not None:
            nao_hab.append((nome, dis[0], dis[1]))
            print(f"  {ei.cc.MD_DISABLED} DESAB {nome}: [{dis[0]}] {dis[1]}")
            continue
        out_base = T_LLVM / flux_path.stem
        exe_path = T_LLVM / f"{flux_path.stem}.exe"
        stdin_input = ei.stdin_para(flux_path)
        print(f"--- {nome} ---")

        try:
            comp = subprocess.run(
                [str(FLUXC), "--no-run", "--target", "llvm", "-o", str(out_base), str(flux_path)],
                cwd=str(RAIZ),
                env=env,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=args.timeout,
            )
            if comp.returncode != 0 or not exe_path.is_file():
                erros += 1
                msg = (comp.stderr or comp.stdout or f"rc={comp.returncode}").strip().splitlines()[-1]
                print(f"FALHA  {nome} (LLVM): {msg}")
                continue

            print(f"  [exe]  {exe_path.name}")
            run_r = subprocess.run(
                [str(exe_path)],
                cwd=str(RAIZ),
                env=env,
                input=stdin_input,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=args.timeout,
            )
            if run_r.returncode == 0:
                acertos += 1
                if run_r.stdout.strip():
                    for linha in run_r.stdout.splitlines():
                        print(f"  | {linha}")
                print(f"  OK    {nome}")
            else:
                erros += 1
                msg = (run_r.stderr or run_r.stdout or f"exit={run_r.returncode}").strip().splitlines()[-1]
                print(f"FALHA  {nome}: {msg}")
        except subprocess.TimeoutExpired:
            erros += 1
            print(f"FALHA  {nome}: TIMEOUT ({args.timeout}s)")

    return ei.print_summary(acertos, erros, nao_hab)


if __name__ == "__main__":
    raise SystemExit(main())
