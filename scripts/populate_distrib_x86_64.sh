#!/usr/bin/env bash
set -euo pipefail

usage() {
    cat << 'EOF'
Uso: bash scripts/populate_distrib_x86_64.sh [OPCOES]

Compila (via cross_populate_wsl.sh) e empacota a distribuicao Linux x86_64 do TheFlux
em distrib/x86_64/flux-<versao>_x86_64_linux.tar.gz (+ .sha256).

Conteudo do pacote:
  bin/, lib/, stdlib/, runtime/include/, web_wasm/, docs/, examples/,
  version.txt, README.md, LICENSE, env.sh e INSTALL.txt

Opcoes:
  --skip-build  Pula a etapa de compilacao e apenas empacota distrib/x86_64/linux/
  -h, --help    Exibe esta mensagem de ajuda e sai

Exemplos:
  bash scripts/populate_distrib_x86_64.sh
  bash scripts/populate_distrib_x86_64.sh --skip-build
EOF
}

case "${1:-}" in
    -h|--help)
        usage
        exit 0
        ;;
    ""|--skip-build) ;;
    *)
        echo "[ERRO] Opcao desconhecida: '${1}'"
        echo "Use --help para ver as opcoes disponiveis."
        exit 1
        ;;
esac

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
bash "$SCRIPT_DIR/_package_linux_dist.sh" "x86_64" "x86_64" "x86_64/linux" "${1:-}"
