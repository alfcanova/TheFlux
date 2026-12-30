"""Compila exemplos .flux para WebAssembly binario `.wasm` (`fluxc --target was-<ver>`) em t_was/.

Uso:
  python examples/exemplos_was.py --ca
  python examples/exemplos_was.py --nr --ver 2.0
  python examples/exemplos_was.py --sa --ver 3.0
  python examples/exemplos_was.py --all --filter Arithmetic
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
T_WAS = RAIZ / "t_was"


def main() -> int:
    ap = argparse.ArgumentParser(description="Compila exemplos .flux para .wasm em t_was/.")
    ap.add_argument("--ca", action="store_true", help="Compila examples/Canon")
    ap.add_argument("--nr", action="store_true", help="Compila examples/NumericalRecipes")
    ap.add_argument("--sa", action="store_true", help="Compila examples/ScientificAlgorithms")
    ap.add_argument("--all", action="store_true", help="Compila todas as suites (--ca --nr --sa)")
    ap.add_argument("--ver", choices=("1.0", "2.0", "3.0"), default="3.0", help="Versao WebAssembly alvo (padrao: 3.0)")
    ap.add_argument("--filter", "-f", default=None, help="Filtra por substring no nome do arquivo")
    ap.add_argument("--timeout", type=int, default=120, help="Timeout em segundos por arquivo")
    args = ap.parse_args()

    if not FLUXC.is_file():
        print(f"[ERRO] Compilador nao encontrado: {FLUXC}")
        return 1

    T_WAS.mkdir(parents=True, exist_ok=True)
    flux_files = ei.coletar_flux(args)
    env = dict(os.environ, FLUX_CI="1", PYTHONIOENCODING="utf-8")
    acertos = 0
    erros = 0
    nao_hab: list[tuple[str, str, str]] = []

    for flux_path in flux_files:
        nome = flux_path.name
        dis = ei.check_disabled(flux_path, f"was_{args.ver}")
        if dis is not None:
            nao_hab.append((nome, dis[0], dis[1]))
            print(f"  {ei.cc.MD_DISABLED} DESAB {nome}: [{dis[0]}] {dis[1]}")
            continue
        out_base = T_WAS / flux_path.stem
        wasm_path = T_WAS / f"{flux_path.stem}.wasm"
        try:
            r = subprocess.run(
                [str(FLUXC), "--no-run", "--target", f"was-{args.ver}", "-o", str(out_base), str(flux_path)],
                cwd=str(RAIZ),
                env=env,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=args.timeout,
            )
            if r.returncode == 0 and wasm_path.is_file():
                acertos += 1
                print(f"  [wasm] {wasm_path.name}")
                print(f"  OK    {nome}")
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
