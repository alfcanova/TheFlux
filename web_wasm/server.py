"""Local HTTP server for the web_wasm runner page.

Serves the project root (so /web_wasm/index.html and /t_was/*.wasm work),
lists .wasm files from t_was/ by default (or another safe directory via ?dir=),
and exposes /api/dirs and /api/fixtures.

Usage:
    python web_wasm/server.py [--port 8000]
"""
from __future__ import annotations

import argparse
import json
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

ROOT = Path(__file__).resolve().parent.parent
WASM_DIR = ROOT / "t_was"


def resolve_wasm_dir(rel_dir: str) -> Path | None:
    clean = (rel_dir or "t_was").replace("\\", "/").strip("/")
    if not clean:
        clean = "t_was"
    cand = (ROOT / clean).resolve()
    try:
        cand.relative_to(ROOT.resolve())
    except ValueError:
        return None
    if not cand.is_dir():
        return None
    return cand


def discover_wasm_dirs() -> list[str]:
    dirs: list[str] = []
    if WASM_DIR.is_dir():
        dirs.append("t_was")
    for rel in ("build/intermediates", "examples", "bin"):
        d = ROOT / rel
        if d.is_dir() and any(p.is_file() and p.suffix.lower() == ".wasm" for p in d.rglob("*.wasm")):
            dirs.append(rel)
    return dirs


def load_wasi_fixtures() -> dict[str, str]:
    fixtures: dict[str, str] = {}
    fix = ROOT / "io_stdlib_fixture.txt"
    if fix.is_file():
        fixtures["io_stdlib_fixture.txt"] = fix.read_text(encoding="utf-8", errors="replace")
    else:
        fixtures["io_stdlib_fixture.txt"] = "conteudo fixture io_stdlib\n"
    return fixtures


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(ROOT), **kwargs)

    def end_headers(self):
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        if self.path.startswith("/api/") or self.path.endswith(".wasm"):
            self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def _send_json(self, code: int, payload: object) -> None:
        data = json.dumps(payload).encode("utf-8")
        self.send_response(code)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        parsed = urlparse(self.path)
        if parsed.path == "/api/dirs":
            self._send_json(200, discover_wasm_dirs())
            return
        if parsed.path == "/api/files":
            qs = parse_qs(parsed.query)
            rel_dir = (qs.get("dir") or ["t_was"])[0]
            target_dir = resolve_wasm_dir(rel_dir)
            if target_dir is None:
                self._send_json(404, [])
                return
            files = sorted(
                p.relative_to(target_dir).as_posix()
                for p in target_dir.rglob("*.wasm")
                if p.is_file()
            )
            self._send_json(200, files)
            return
        if parsed.path == "/api/fixtures":
            self._send_json(200, load_wasi_fixtures())
            return
        super().do_GET()

    def log_message(self, fmt, *args):
        print(f"[web_wasm] {self.address_string()} - {fmt % args}")


def main() -> None:
    parser = argparse.ArgumentParser(description="TheFlux web_wasm runner server")
    parser.add_argument("--port", type=int, default=8000)
    args = parser.parse_args()

    if not WASM_DIR.is_dir():
        print(f"Erro: pasta {WASM_DIR} nao encontrada.")
        raise SystemExit(1)

    httpd = ThreadingHTTPServer(("127.0.0.1", args.port), Handler)
    print(f"Servidor rodando em http://localhost:{args.port}/web_wasm/")
    print(f"Listando arquivos de: {WASM_DIR}")
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        print("\nEncerrando...")


if __name__ == "__main__":
    main()
