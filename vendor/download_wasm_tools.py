#!/usr/bin/env python3
"""Baixa e extrai as toolchains WebAssembly em vendor/ (wabt, wasmer, wasm-tools, wasi-sdk)."""

from __future__ import annotations

import argparse
import os
import shutil
import sys
import tarfile
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

VENDOR_DIR = Path(__file__).resolve().parent

TOOLS: list[dict[str, object]] = [
    {
        "key": "wabt",
        "target_dir": "wabt-1.0.42",
        "archive": "wabt-1.0.42-windows-x64.tar.gz",
        "urls": [
            "https://github.com/WebAssembly/wabt/releases/download/1.0.42/wabt-1.0.42-windows-x64.tar.gz",
        ],
    },
    {
        "key": "wasmer",
        "target_dir": "wasmer-7.6.0",
        "archive": "wasmer-7.6.0_windows-amd64.tar.gz",
        "urls": [
            "https://github.com/wasmerio/wasmer/releases/download/v7.6.0/wasmer-windows-amd64.tar.gz",
        ],
    },
    {
        "key": "wasm-tools",
        "target_dir": "wasm-tools-1.264.0",
        "archive": "wasm-tools-1.264.0-x86_64-windows.zip",
        "urls": [
            "https://github.com/bytecodealliance/wasm-tools/releases/download/v1.264.0/wasm-tools-1.264.0-x86_64-windows.zip",
        ],
    },
    {
        "key": "wasi-sdk",
        "target_dir": "wasi-sdk-34.0",
        "archive": "wasi-sdk-34.0-x86_64-windows.tar.gz",
        "urls": [
            "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-34/wasi-sdk-34.0-x86_64-windows.tar.gz",
        ],
    },
]


def _download(url: str, dest: Path) -> None:
    print(f"  -> Baixando {url} ...")
    req = urllib.request.Request(url, headers={"User-Agent": "TheFlux-Vendor-Setup/1.1.0"})
    with urllib.request.urlopen(req, timeout=120) as resp, open(dest, "wb") as out:
        total = resp.headers.get("Content-Length")
        total_i = int(total) if total and total.isdigit() else 0
        done = 0
        while True:
            chunk = resp.read(1024 * 256)
            if not chunk:
                break
            out.write(chunk)
            done += len(chunk)
            if total_i > 0:
                pct = done * 100.0 / total_i
                print(f"\r     {done / (1024 * 1024):.1f} / {total_i / (1024 * 1024):.1f} MB ({pct:.1f}%)", end="", flush=True)
        if total_i > 0:
            print()


def _extract_to(archive: Path, target_dir: Path) -> None:
    staging = VENDOR_DIR / f".staging_{target_dir.name}"
    if staging.exists():
        shutil.rmtree(staging)
    staging.mkdir(parents=True, exist_ok=True)

    try:
        if archive.name.endswith(".zip"):
            with zipfile.ZipFile(archive, "r") as zf:
                zf.extractall(staging)
        elif archive.name.endswith(".tar.gz") or archive.name.endswith(".tgz"):
            with tarfile.open(archive, "r:gz") as tf:
                tf.extractall(staging)
        else:
            raise RuntimeError(f"Formato de arquivo não suportado: {archive.name}")

        entries = [p for p in staging.iterdir() if p.name != "__MACOSX"]
        if len(entries) == 1 and entries[0].is_dir():
            src_root = entries[0]
        else:
            src_root = staging

        if target_dir.exists():
            shutil.rmtree(target_dir)
        shutil.move(str(src_root), str(target_dir))
    finally:
        if staging.exists():
            shutil.rmtree(staging, ignore_errors=True)


def main() -> int:
    parser = argparse.ArgumentParser(description="Baixa e instala toolchains WebAssembly em vendor/.")
    parser.add_argument("--only", nargs="+", choices=[str(t["key"]) for t in TOOLS], help="Baixa apenas ferramentas específicas")
    parser.add_argument("--force", action="store_true", help="Rebaixa e sobrescreve pastas já existentes")
    parser.add_argument("--keep-archives", action="store_true", help="Mantém os arquivos .zip/.tar.gz após extrair")
    args = parser.parse_args()

    selected = set(args.only) if args.only else {str(t["key"]) for t in TOOLS}
    ok = True

    for tool in TOOLS:
        key = str(tool["key"])
        if key not in selected:
            continue

        target_dir = VENDOR_DIR / str(tool["target_dir"])
        archive = VENDOR_DIR / str(tool["archive"])
        urls: list[str] = list(tool["urls"])  # type: ignore[arg-type]

        if target_dir.exists() and not args.force:
            print(f"[OK] {key}: '{target_dir.name}' já existe (use --force para reinstalar).")
            continue

        print(f"[*] Preparando {key} -> {target_dir} ...")
        if not archive.exists() or args.force:
            downloaded = False
            for u in urls:
                try:
                    _download(u, archive)
                    downloaded = True
                    break
                except (urllib.error.URLError, OSError) as exc:
                    print(f"  [!] Falha ao baixar {u}: {exc}", file=sys.stderr)
            if not downloaded:
                ok = False
                continue

        print(f"  -> Extraindo {archive.name} ...")
        _extract_to(archive, target_dir)
        if not args.keep_archives and archive.exists():
            os.remove(archive)
        print(f"[OK] {key} instalado em {target_dir}.")

    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
