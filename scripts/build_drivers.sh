#!/usr/bin/env bash
set -euo pipefail

usage() {
    cat << 'EOF'
Uso: bash scripts/build_drivers.sh <ARQUITETURA>

Recompila nativamente para distrib/<dist>/bin/ (linkando contra
distrib/<dist>/lib/libfluxrt.a, sem alterar bin/ ou lib/ do Windows):
  1. Drivers da raiz (./flux_*.flux -> distrib/<dist>/bin/flux_*)
  2. Executores de suites (examples/examples_*.flux e examples/compliance.flux)

Arquiteturas suportadas:
  x86_64        -> distrib/x86_64/linux/bin/ (x86_64-unknown-linux-gnu)
  aarch64       -> distrib/aarch64/bin/      (aarch64-unknown-linux-gnu)
  riscv64       -> distrib/riscv64/bin/      (riscv64-unknown-linux-gnu)

Pre-requisitos:
  distrib/<dist>/lib/libfluxrt.a (via scripts/build_runtime.sh <arch>),
  compilador fluxc disponivel, clang e ld.lld.

Opcoes:
  -h, --help    Exibe esta mensagem de ajuda e sai

Exemplos:
  bash scripts/build_drivers.sh x86_64
  bash scripts/build_drivers.sh aarch64
  bash scripts/build_drivers.sh riscv64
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

ARCH="$1"
case "$ARCH" in
    x86_64)
        TRIPLE="x86_64-unknown-linux-gnu"
        DIST_REL="x86_64/linux"
        ;;
    aarch64)
        TRIPLE="aarch64-unknown-linux-gnu"
        DIST_REL="aarch64"
        ;;
    riscv64)
        TRIPLE="riscv64-unknown-linux-gnu"
        DIST_REL="riscv64"
        ;;
    *)
        echo "[ERRO] Arquitetura desconhecida: '$ARCH'."
        echo "Use: x86_64, aarch64 ou riscv64 (ou --help para mais detalhes)."
        exit 1
        ;;
esac

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${ROOT_DIR}"

DIST_BASE="${ROOT_DIR}/distrib/${DIST_REL}"
INTER_DIR="${ROOT_DIR}/build/intermediates/linux/${ARCH}/drivers"

echo "=============================================================================="
echo "[TheFlux] Recompilacao de Drivers e Suites Linux (${ARCH} -> distrib/${DIST_REL}/bin)"
echo "=============================================================================="

for tool in clang ld.lld; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "[ERRO] Ferramenta '$tool' nao encontrada no PATH."
        exit 1
    fi
done

if [ ! -f "${DIST_BASE}/lib/libfluxrt.a" ]; then
    echo "[ERRO] distrib/${DIST_REL}/lib/libfluxrt.a nao encontrado."
    echo "Execute primeiro: bash scripts/build_runtime.sh ${ARCH}"
    exit 1
fi

HOST_RAW="$(uname -m)"
case "$HOST_RAW" in
    x86_64|amd64) HOST_ARCH="x86_64" ;;
    aarch64|arm64) HOST_ARCH="aarch64" ;;
    riscv64) HOST_ARCH="riscv64" ;;
    *) HOST_ARCH="$HOST_RAW" ;;
esac

EMIT_CMD=()
if [ "$HOST_ARCH" = "$ARCH" ] && [ -f "${DIST_BASE}/bin/fluxc" ]; then
    EMIT_CMD=("${DIST_BASE}/bin/fluxc")
elif [ "$HOST_ARCH" = "x86_64" ] && [ -f "${ROOT_DIR}/distrib/x86_64/linux/bin/fluxc" ]; then
    EMIT_CMD=("${ROOT_DIR}/distrib/x86_64/linux/bin/fluxc")
elif [ -f "${ROOT_DIR}/bin/fluxc.exe" ]; then
    EMIT_CMD=("${ROOT_DIR}/bin/fluxc.exe")
elif [ -f "${DIST_BASE}/bin/fluxc" ]; then
    QEMU_BIN="qemu-${ARCH}-static"
    SYSROOT_DIR="/usr/${ARCH}-linux-gnu"
    if ! command -v "$QEMU_BIN" >/dev/null 2>&1; then
        echo "[ERRO] Nenhum fluxc nativo encontrado e '${QEMU_BIN}' nao esta instalado."
        exit 1
    fi
    if [ -d "$SYSROOT_DIR" ]; then
        EMIT_CMD=("$QEMU_BIN" -L "$SYSROOT_DIR" "${DIST_BASE}/bin/fluxc")
    else
        EMIT_CMD=("$QEMU_BIN" "${DIST_BASE}/bin/fluxc")
    fi
else
    echo "[ERRO] Nenhum compilador fluxc encontrado."
    echo "Execute primeiro: bash scripts/bootstrap.sh ${ARCH}"
    exit 1
fi

mkdir -p "${DIST_BASE}/bin" "${INTER_DIR}"
shopt -s nullglob

compile_driver() {
    local src_file="$1"
    local out_name="$2"
    local ll_prefix="${INTER_DIR}/${out_name}"
    local out_bin="${DIST_BASE}/bin/${out_name}"

    echo "    [*] Compilando ${src_file} -> distrib/${DIST_REL}/bin/${out_name} (${TRIPLE})..."
    rm -f "${out_bin}" "${ll_prefix}.ll"
    "${EMIT_CMD[@]}" --no-run --target llvm --emit-llvm \
        --arch "$ARCH" --target-triple "$TRIPLE" \
        -o "${ll_prefix}" "${src_file}" >/dev/null 2>&1 || true

    if [ ! -f "${ll_prefix}.ll" ]; then
        echo "[ERRO] Falha ao emitir LLVM IR para ${src_file}."
        exit 1
    fi

    clang --target="$TRIPLE" -fuse-ld=lld -O2 \
        -Wno-deprecated-declarations -Wno-override-module \
        -o "${out_bin}" "${ll_prefix}.ll" \
        -L"${DIST_BASE}/lib" -lfluxrt -lm -lpthread -ldl

    chmod +x "${out_bin}"
    rm -f "${ll_prefix}.ll"
}

TOTAL_DRIVERS=0
TOTAL_EXAMPLES=0

# 1. Recompilacao de ./flux_*.flux -> distrib/<dist>/bin/flux_*
echo "[+] [1/2] Recompilando drivers da raiz (./flux_*.flux)..."
for f in flux_*.flux; do
    base="$(basename "${f}" .flux)"
    compile_driver "${f}" "${base}"
    TOTAL_DRIVERS=$((TOTAL_DRIVERS + 1))
done
echo "[OK] ${TOTAL_DRIVERS} drivers flux_* gerados em distrib/${DIST_REL}/bin/."

# 2. Recompilacao de examples/examples_*.flux -> distrib/<dist>/bin/examples_*
echo "[+] [2/2] Recompilando executores de exemplos (examples/examples_*.flux)..."
for f in examples/examples_*.flux; do
    base="$(basename "${f}" .flux)"
    compile_driver "${f}" "${base}"
    TOTAL_EXAMPLES=$((TOTAL_EXAMPLES + 1))
done
if [ -f "examples/compliance.flux" ]; then
    compile_driver "examples/compliance.flux" "compliance"
    TOTAL_EXAMPLES=$((TOTAL_EXAMPLES + 1))
fi
echo "[OK] ${TOTAL_EXAMPLES} executores examples_* e compliance gerados em distrib/${DIST_REL}/bin/."

echo "=============================================================================="
echo "[SUCESSO] Recompilacao concluida (${ARCH}: ${TOTAL_DRIVERS} drivers + ${TOTAL_EXAMPLES} suites)."
echo "=============================================================================="
