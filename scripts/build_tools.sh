#!/usr/bin/env bash
set -euo pipefail

usage() {
    cat << 'EOF'
Uso: bash scripts/build_tools.sh <ARQUITETURA>

Compila nativamente todas as ferramentas do TheFlux em src/tools/* para
distrib/<dist>/bin/, linkando exclusivamente contra distrib/<dist>/lib/libfluxrt.a
(sem alterar bin/ ou lib/ do Windows):
  - Ferramentas Flux (fluxbuilder, fluxfmt, fluxlinter, fluxlsp, fluxwas, fluxwast)
  - Runner FVM v2 Nativo Rust (fluxvm com suporte a servico systemd/Unix socket)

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
  bash scripts/build_tools.sh x86_64
  bash scripts/build_tools.sh aarch64
  bash scripts/build_tools.sh riscv64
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
        RUST_TARGET="x86_64-unknown-linux-gnu"
        DIST_REL="x86_64/linux"
        ;;
    aarch64)
        TRIPLE="aarch64-unknown-linux-gnu"
        RUST_TARGET="aarch64-unknown-linux-gnu"
        DIST_REL="aarch64"
        ;;
    riscv64)
        TRIPLE="riscv64-unknown-linux-gnu"
        RUST_TARGET="riscv64gc-unknown-linux-gnu"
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

if [ -d "${HOME}/.cargo/bin" ]; then
    export PATH="${HOME}/.cargo/bin:${PATH}"
fi

DIST_BASE="${ROOT_DIR}/distrib/${DIST_REL}"
INTER_DIR="${ROOT_DIR}/build/intermediates/linux/${ARCH}/tools"

echo "=============================================================================="
echo "[TheFlux] Compilacao Nativa de Ferramentas Linux (${ARCH} -> distrib/${DIST_REL}/bin)"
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

if [ ! -d "src/tools" ]; then
    echo "[ERRO] Diretorio src/tools nao encontrado."
    exit 1
fi

HOST_RAW="$(uname -m)"
case "$HOST_RAW" in
    x86_64|amd64) HOST_ARCH="x86_64" ;;
    aarch64|arm64) HOST_ARCH="aarch64" ;;
    riscv64) HOST_ARCH="riscv64" ;;
    *) HOST_ARCH="$HOST_RAW" ;;
esac

# Seleciona o emissor de LLVM IR mais rapido disponivel (sempre somente leitura)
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

TOTAL_TOOLS=0

compile_tool() {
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

    if [ -f "scripts/patch_tool_ll.py" ]; then
        python3 scripts/patch_tool_ll.py "${ll_prefix}.ll" 2>/dev/null || python scripts/patch_tool_ll.py "${ll_prefix}.ll" 2>/dev/null || true
    fi

    clang --target="$TRIPLE" -fuse-ld=lld -O2 \
        -Wno-deprecated-declarations -Wno-override-module \
        -o "${out_bin}" "${ll_prefix}.ll" \
        -L"${DIST_BASE}/lib" -lfluxrt -lm -lpthread -ldl

    chmod +x "${out_bin}"
    rm -f "${ll_prefix}.ll"
    TOTAL_TOOLS=$((TOTAL_TOOLS + 1))
}

# 1. Compilacao de arquivos diretos em src/tools/*.flux
for f in src/tools/*.flux; do
    base="$(basename "${f}" .flux)"
    compile_tool "${f}" "${base}"
done

# 2. Compilacao de ferramentas organizadas em subpastas src/tools/<nome>/
for d in src/tools/*/; do
    [ -d "${d}" ] || continue
    tool_name="$(basename "${d}")"
    if [ "${tool_name}" = "fluxvm" ]; then
        echo "    [*] Compilando FVM v2 Nativo Rust -> distrib/${DIST_REL}/bin/fluxvm (${RUST_TARGET})..."
        rm -f "${DIST_BASE}/bin/fluxvm"
        cargo build --manifest-path "${ROOT_DIR}/runtime/Cargo.toml" --release -p fluxvm --target "${RUST_TARGET}"
        cp -f "${ROOT_DIR}/runtime/target/${RUST_TARGET}/release/fluxvm" "${DIST_BASE}/bin/fluxvm"
        chmod +x "${DIST_BASE}/bin/fluxvm"
        mkdir -p "${ROOT_DIR}/build/lkg/${ARCH}/last-good" "${DIST_BASE}/bootstrap/seed/bin"
        cp -f "${DIST_BASE}/bin/fluxvm" "${ROOT_DIR}/build/lkg/${ARCH}/last-good/fluxvm"
        cp -f "${DIST_BASE}/bin/fluxvm" "${DIST_BASE}/bootstrap/seed/bin/fluxvm"
        TOTAL_TOOLS=$((TOTAL_TOOLS + 1))
    elif [ -f "src/tools/${tool_name}/${tool_name}.flux" ]; then
        compile_tool "src/tools/${tool_name}/${tool_name}.flux" "${tool_name}"
    elif [ -f "src/tools/${tool_name}/main.flux" ]; then
        compile_tool "src/tools/${tool_name}/main.flux" "${tool_name}"
    else
        for f in "src/tools/${tool_name}"/*.flux; do
            base="$(basename "${f}" .flux)"
            compile_tool "${f}" "${base}"
        done
    fi
done

if [ "${TOTAL_TOOLS}" -eq 0 ]; then
    echo "[AVISO] Nenhuma ferramenta encontrada em src/tools/."
else
    echo "[OK] ${TOTAL_TOOLS} ferramenta(s) compilada(s) em distrib/${DIST_REL}/bin/."
fi

echo "=============================================================================="
echo "[SUCESSO] Compilacao de src/tools concluida (${ARCH}: ${TOTAL_TOOLS} ferramenta(s))."
echo "=============================================================================="
