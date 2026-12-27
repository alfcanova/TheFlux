"""Consolida todos os exemplos .flux de Canon, NumericalRecipes e ScientificAlgorithms
em um único arquivo `examples/all/flux.txt`.

Formato por arquivo:
  1) Nome do arquivo em MAIÚSCULA
  2) Código completo do arquivo
  3) Linha em branco

Uso:
  python examples/generate_all_flux.py
"""
from __future__ import annotations

from pathlib import Path
import sys

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8", line_buffering=True)

EXAMPLES_DIR = Path(__file__).resolve().parent
SUITES: tuple[str, ...] = (
    "Canon",
    "NumericalRecipes",
    "ScientificAlgorithms",
)
OUT_DIR = EXAMPLES_DIR / "all"
OUT_FILE = OUT_DIR / "flux.txt"


def collect_flux_files(suite_dir: Path) -> list[Path]:
    if not suite_dir.is_dir():
        return []
    files = [
        p
        for p in suite_dir.rglob("*")
        if p.is_file() and p.suffix.lower() == ".flux"
    ]
    files.sort(key=lambda p: p.relative_to(suite_dir).as_posix().lower())
    return files


def main() -> int:
    OUT_DIR.mkdir(parents=True, exist_ok=True)

    counts: dict[str, int] = {}
    total_files = 0

    with OUT_FILE.open("w", encoding="utf-8", newline="\n") as out:
        for suite in SUITES:
            suite_dir = EXAMPLES_DIR / suite
            suite_files = collect_flux_files(suite_dir)
            counts[suite] = len(suite_files)
            for flux_path in suite_files:
                header = flux_path.name.upper()
                code = flux_path.read_text(encoding="utf-8-sig")
                if code and not code.endswith("\n"):
                    code += "\n"
                out.write(f"{header}\n")
                out.write(code)
                out.write("\n")
                total_files += 1

    size_bytes = OUT_FILE.stat().st_size
    breakdown = ", ".join(f"{k}={v}" for k, v in counts.items())
    print(f"[OK] Gerado: {OUT_FILE}")
    print(f"[OK] Total de exemplos copiados: {total_files} ({breakdown}) | {size_bytes:,} bytes")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
