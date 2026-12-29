#!/usr/bin/env bash
set -e

usage() {
    cat << 'EOF'
Uso: bash scripts/build_runtime.sh <ARQUITETURA>

Compila o Runtime Modular C do TheFlux (libfluxrt.a) para uma arquitetura Linux.

Arquiteturas suportadas:
  x86_64        Compila para Linux x86_64 (-> distrib/x86_64/linux/lib/libfluxrt.a)
  aarch64       Compila para Linux ARM64  (-> distrib/aarch64/lib/libfluxrt.a)
  riscv64       Compila para Linux RISC-V (-> distrib/riscv64/lib/libfluxrt.a)

Opcoes:
  -h, --help    Exibe esta mensagem de ajuda e sai

Exemplos:
  bash scripts/build_runtime.sh x86_64
  bash scripts/build_runtime.sh aarch64
  bash scripts/build_runtime.sh riscv64
EOF
}

case "${1:-}" in
    -h|--help)
        usage
        exit 0
        ;;
    "")
        echo "[ERRO] Arquitetura obrigatoria nao informada."
        echo ""
        usage
        exit 1
        ;;
esac

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

ARCH_DIR="$1"
case "$ARCH_DIR" in
    x86_64) ARCH_DIR="x86_64"; DIST_DIR="x86_64/linux" ;;
    aarch64) ARCH_DIR="aarch64"; DIST_DIR="aarch64" ;;
    riscv64) ARCH_DIR="riscv64"; DIST_DIR="riscv64" ;;
    *)
        echo "[ERRO] Arquitetura desconhecida: '$ARCH_DIR'."
        echo "Use: x86_64, aarch64 ou riscv64 (ou --help para mais detalhes)."
        exit 1
        ;;
esac

echo "=============================================================================="
echo "[TheFlux] Compilando Runtime Rust para distrib/${DIST_DIR}/lib/libfluxrt.a"
echo "=============================================================================="

mkdir -p "$ROOT_DIR/distrib/${DIST_DIR}/lib"

RUST_TARGET=""
case "$ARCH_DIR" in
    x86_64)  RUST_TARGET="x86_64-unknown-linux-gnu" ;;
    aarch64) RUST_TARGET="aarch64-unknown-linux-gnu" ;;
    riscv64) RUST_TARGET="riscv64gc-unknown-linux-gnu" ;;
esac

if [ -d "$HOME/.cargo/bin" ]; then
    export PATH="$HOME/.cargo/bin:$PATH"
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "[ERRO] Cargo (Rust) nao encontrado no PATH."
    exit 1
fi

cd "$ROOT_DIR"
cargo build --manifest-path "$ROOT_DIR/runtime/Cargo.toml" --release -p fluxrt --target "$RUST_TARGET"
cp -f "$ROOT_DIR/runtime/target/${RUST_TARGET}/release/libfluxrt.a" "$ROOT_DIR/distrib/${DIST_DIR}/lib/libfluxrt.a"
echo "[OK] distrib/${DIST_DIR}/lib/libfluxrt.a gerado com sucesso (Rust)."
