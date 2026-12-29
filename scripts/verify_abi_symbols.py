#!/usr/bin/env python3
"""Verify that a compiled libfluxrt.a / fluxrt.lib exports all baseline ABI symbols."""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASELINE = ROOT / "runtime" / "abi_baseline_symbols.txt"


def extract_symbols(lib_path: Path) -> set[str]:
    proc = subprocess.run(
        ["llvm-nm", "--defined-only", "--extern-only", str(lib_path)],
        capture_output=True,
        text=True,
        check=True,
    )
    syms = set()
    for line in proc.stdout.splitlines():
        parts = line.strip().split()
        if len(parts) >= 3 and parts[-2] in ("T", "W", "D", "R", "B"):
            syms.add(parts[-1])
        elif len(parts) == 2 and parts[0] in ("T", "W", "D", "R", "B"):
            syms.add(parts[1])
    return syms


def main() -> int:
    if len(sys.argv) < 2:
        print("Uso: python scripts/verify_abi_symbols.py <caminho/libfluxrt.a>")
        return 2
    lib_path = Path(sys.argv[1])
    if not lib_path.exists():
        print(f"[ERRO] Arquivo nao encontrado: {lib_path}")
        return 1
    expected = {
        line.strip()
        for line in BASELINE.read_text(encoding="utf-8-sig").splitlines()
        if line.strip()
    }
    actual = extract_symbols(lib_path)
    missing = sorted(expected - actual)
    present = len(expected) - len(missing)
    print(f"[ABI Check] {lib_path}: {present}/{len(expected)} simbolos baseline presentes.")
    if missing:
        print(f"[ERRO] {len(missing)} simbolo(s) ausente(s):")
        for sym in missing[:40]:
            print(f"  - {sym}")
        if len(missing) > 40:
            print(f"  ... e mais {len(missing) - 40}")
        return 1
    print("[OK] Paridade 100% de simbolos ABI confirmada.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
