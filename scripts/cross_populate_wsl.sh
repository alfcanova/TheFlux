#!/usr/bin/env bash
set -euo pipefail

# ==============================================================================
# TheFlux: Cross-Populate Linux (x86_64, aarch64 e riscv64) a partir do Debian WSL2
# Pre-requisitos no Debian WSL2:
#   sudo apt-get update && sudo apt-get install -y \
#       clang llvm lld gcc-aarch64-linux-gnu gcc-riscv64-linux-gnu \
#       libc6-dev-arm64-cross libc6-dev-riscv64-cross qemu-user-static
# ==============================================================================

usage() {
    cat << 'EOF'
Uso: bash scripts/cross_populate_wsl.sh [ALVO] [OPCOES]

Compila o runtime Rust (libfluxrt.a), emite LLVM IR via bin/fluxc.exe, linka os
binarios ELF (fluxc, fluxwas, fluxwast, fluxbuilder, fluxfmt, fluxlinter, fluxlsp),
compila o runner nativo FVM v2 Rust (fluxvm) e atualiza distrib/<arch>/bootstrap/seed.

Alvos disponiveis:
  x86_64        Popula distrib/x86_64/linux/ (x86_64-unknown-linux-gnu)
  aarch64       Popula distrib/aarch64/      (aarch64-unknown-linux-gnu)
  riscv64       Popula distrib/riscv64/      (riscv64-unknown-linux-gnu)
  all           Popula todas as 3 arquiteturas Linux acima (padrao)

Pre-requisitos no Debian WSL2:
  clang, llvm-ar, ld.lld, gcc-aarch64-linux-gnu, gcc-riscv64-linux-gnu,
  libc6-dev-arm64-cross, libc6-dev-riscv64-cross (opcional: qemu-user-static)

Opcoes:
  -h, --help    Exibe esta mensagem de ajuda e sai

Exemplos:
  bash scripts/cross_populate_wsl.sh all
  bash scripts/cross_populate_wsl.sh x86_64
  bash scripts/cross_populate_wsl.sh aarch64
  bash scripts/cross_populate_wsl.sh riscv64
EOF
}

case "${1:-}" in
    -h|--help)
        usage
        exit 0
        ;;
esac

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT_DIR"

if [ -d "$HOME/.cargo/bin" ]; then
    export PATH="$HOME/.cargo/bin:$PATH"
fi

for tool in clang llvm-ar ld.lld; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "[ERRO] Ferramenta '$tool' nao encontrada no Debian WSL2."
        echo "Instale com:"
        echo "  sudo apt-get update && sudo apt-get install -y clang llvm lld gcc-aarch64-linux-gnu gcc-riscv64-linux-gnu qemu-user-static"
        exit 1
    fi
done

FLUXC_WIN="$ROOT_DIR/bin/fluxc.exe"

populate_arch() {
    local ARCH="$1"
    local TRIPLE="$2"
    local RUNTIME_KEY="${3:-$ARCH}"
    local DIST_SUBDIR="${4:-$ARCH}"
    local DIST_BASE="$ROOT_DIR/distrib/$DIST_SUBDIR"
    local TOOL_SRCS=(
        "fluxc:src/main.flux"
        "fluxwas:src/tools/fluxwas/fluxwas.flux"
        "fluxwast:src/tools/fluxwast/fluxwast.flux"
        "fluxbuilder:src/tools/fluxbuilder/fluxbuilder.flux"
        "fluxfmt:src/tools/fluxfmt/fluxfmt.flux"
        "fluxlinter:src/tools/fluxlinter/fluxlinter.flux"
        "fluxlsp:src/tools/fluxlsp/fluxlsp.flux"
    )

    echo "=============================================================================="
    echo "[TheFlux] Populando arquitetura: $ARCH ($TRIPLE) -> distrib/$DIST_SUBDIR"
    echo "=============================================================================="

    mkdir -p "$DIST_BASE/bin" "$DIST_BASE/lib" \
             "$DIST_BASE/bootstrap/seed/bin" \
             "$DIST_BASE/bootstrap/seed/lib" \
             "$DIST_BASE/bootstrap/seed/ir" \
             "$ROOT_DIR/build/cross/$ARCH"

    # 1. Compilar libfluxrt.a para a arquitetura alvo
    bash "$ROOT_DIR/scripts/build_runtime.sh" "$RUNTIME_KEY"

    # 2. Gerar LLVM IR (.ll) e linkar binarios ELF
    for entry in "${TOOL_SRCS[@]}"; do
        local name="${entry%%:*}"
        local src="${entry#*:}"
        if [ ! -f "$ROOT_DIR/$src" ]; then
            echo "  [AVISO] Fonte nao encontrado, pulando: $src"
            continue
        fi
        local ir_prefix="build/cross/$ARCH/$name"
        if [ -f "$FLUXC_WIN" ]; then
            rm -f "${ir_prefix}.ll"
            # fluxc.exe emite o .ll para o triple alvo; o link no host Windows pode falhar por falta de sysroot Linux,
            # entao validamos a presenca do .ll e linkamos abaixo com clang/lld nativo do Debian WSL2.
            "$FLUXC_WIN" --no-run --target llvm --emit-llvm --arch "$ARCH" --target-triple "$TRIPLE" -o "$ir_prefix" "$src" >/dev/null 2>&1 || true
            if [ ! -f "${ir_prefix}.ll" ]; then
                echo "  [ERRO] Falha ao emitir LLVM IR para $name ($ARCH)"
                exit 1
            fi
        elif [ -f "$DIST_BASE/bootstrap/seed/ir/${name}.ll" ]; then
            cp -f "$DIST_BASE/bootstrap/seed/ir/${name}.ll" "${ir_prefix}.ll"
        else
            echo "  [ERRO] Sem fluxc.exe nem IR pre-gerado para $name ($ARCH)"
            continue
        fi

        if [ "$name" != "fluxc" ] && [ -f "$ROOT_DIR/scripts/patch_tool_ll.py" ]; then
            python3 "$ROOT_DIR/scripts/patch_tool_ll.py" "${ir_prefix}.ll" 2>/dev/null || python "$ROOT_DIR/scripts/patch_tool_ll.py" "${ir_prefix}.ll" 2>/dev/null || true
        fi

        echo "  [+] Linkando distrib/$DIST_SUBDIR/bin/$name ($TRIPLE)..."
        clang --target="$TRIPLE" -fuse-ld=lld -O2 -Wno-deprecated-declarations -Wno-override-module \
            -o "$DIST_BASE/bin/$name" "${ir_prefix}.ll" \
            -L"$DIST_BASE/lib" -lfluxrt -lm -lpthread -ldl
    done

    # 2b. Compilar bin/fluxvm (FVM v2 Nativo Rust + systemd/Unix Domain Socket IPC)
    local RUST_TARGET="$TRIPLE"
    if [ "$ARCH" = "riscv64" ]; then RUST_TARGET="riscv64gc-unknown-linux-gnu"; fi
    echo "  [+] Compilando distrib/$DIST_SUBDIR/bin/fluxvm (FVM v2 Nativo Rust, $RUST_TARGET)..."
    cargo build --manifest-path "$ROOT_DIR/runtime/Cargo.toml" --release -p fluxvm --target "$RUST_TARGET"
    cp -f "$ROOT_DIR/runtime/target/$RUST_TARGET/release/fluxvm" "$DIST_BASE/bin/fluxvm"
    chmod +x "$DIST_BASE/bin/fluxvm"

    # 3. Atualizar distrib/<arch>/bootstrap/seed
    if [ -f "$ROOT_DIR/build/cross/$ARCH/fluxc.ll" ]; then
        cp -f "$ROOT_DIR/build/cross/$ARCH/fluxc.ll" "$DIST_BASE/bootstrap/seed/ir/stage1.ll"
    fi
    cp -f "$DIST_BASE/lib/libfluxrt.a" "$DIST_BASE/bootstrap/seed/lib/libfluxrt.a"
    for b in fluxc fluxvm; do
        if [ -f "$DIST_BASE/bin/$b" ]; then
            cp -f "$DIST_BASE/bin/$b" "$DIST_BASE/bootstrap/seed/bin/$b"
        fi
    done

    echo "[OK] $ARCH populado em $DIST_BASE/"
}

REQ_ARCH="${1:-all}"
case "$REQ_ARCH" in
    x86_64) populate_arch "x86_64" "x86_64-unknown-linux-gnu" "x86_64" "x86_64/linux" ;;
    aarch64) populate_arch "aarch64" "aarch64-unknown-linux-gnu" "aarch64" "aarch64" ;;
    riscv64) populate_arch "riscv64" "riscv64-unknown-linux-gnu" "riscv64" "riscv64" ;;
    all)
        populate_arch "x86_64" "x86_64-unknown-linux-gnu" "x86_64" "x86_64/linux"
        populate_arch "aarch64" "aarch64-unknown-linux-gnu" "aarch64" "aarch64"
        populate_arch "riscv64" "riscv64-unknown-linux-gnu" "riscv64" "riscv64"
        ;;
    *)
        echo "[ERRO] Alvo desconhecido: '$REQ_ARCH'"
        echo "Uso: bash scripts/cross_populate_wsl.sh [x86_64|aarch64|riscv64|all] (ou --help)"
        exit 1
        ;;
esac
