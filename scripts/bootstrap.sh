#!/usr/bin/env bash
set -euo pipefail

usage() {
    cat << 'EOF'
Uso: bash scripts/bootstrap.sh <ARQUITETURA>

Executa o pipeline completo de bootstrapping Linux (fixpoint deterministico)
isolado dentro de distrib/, sem alterar bin/ ou lib/ do Windows:
  0. Snapshot pre-build em build/lkg/<arch>/prev/
  1. [Boot-0]   Compilacao do runtime Rust (distrib/<dist>/lib/libfluxrt.a)
  2. [Boot-0.5] Preparacao do compilador semente (distrib/<dist>/bin/fluxc)
  3. [Boot-1]   Verificacao de autonomia (nativo ou via qemu-*-static)
  4. [Boot-2]   Certificacao de fixpoint (stage2.ll == stage3.ll)
  5. Atualizacao de distrib/<dist>/bootstrap/seed/ e build/lkg/<arch>/last-good/
     (fluxvm e demais ferramentas sao compilados via scripts/build_tools.sh <arch>)

Arquiteturas suportadas:
  x86_64        -> distrib/x86_64/linux/ (x86_64-unknown-linux-gnu)
  aarch64       -> distrib/aarch64/      (aarch64-unknown-linux-gnu)
  riscv64       -> distrib/riscv64/      (riscv64-unknown-linux-gnu)

Pre-requisitos:
  clang, llvm-ar, ld.lld (e qemu-aarch64-static / qemu-riscv64-static para cross-bootstrap)

Opcoes:
  -h, --help    Exibe esta mensagem de ajuda e sai

Exemplos:
  bash scripts/bootstrap.sh x86_64
  bash scripts/bootstrap.sh aarch64
  bash scripts/bootstrap.sh riscv64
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
INTER_DIR="${ROOT_DIR}/build/intermediates/linux/${ARCH}"
LKG_DIR="${ROOT_DIR}/build/lkg/${ARCH}"

echo "=============================================================================="
echo "[TheFlux] Pipeline de Bootstrapping Linux (${ARCH} -> distrib/${DIST_REL})"
echo "=============================================================================="

for tool in clang llvm-ar ld.lld; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "[ERRO] Ferramenta '$tool' nao encontrada no PATH."
        exit 1
    fi
done

HOST_RAW="$(uname -m)"
case "$HOST_RAW" in
    x86_64|amd64) HOST_ARCH="x86_64" ;;
    aarch64|arm64) HOST_ARCH="aarch64" ;;
    riscv64) HOST_ARCH="riscv64" ;;
    *) HOST_ARCH="$HOST_RAW" ;;
esac

RUN_CMD=()
if [ "$HOST_ARCH" != "$ARCH" ]; then
    QEMU_BIN="qemu-${ARCH}-static"
    SYSROOT_DIR="/usr/${ARCH}-linux-gnu"
    if ! command -v "$QEMU_BIN" >/dev/null 2>&1; then
        echo "[ERRO] Cross-bootstrap de ${ARCH} em host ${HOST_ARCH} requer '${QEMU_BIN}'."
        echo "Instale no Debian: sudo apt-get install -y qemu-user-static"
        exit 1
    fi
    if [ -d "$SYSROOT_DIR" ]; then
        RUN_CMD=("$QEMU_BIN" -L "$SYSROOT_DIR")
    else
        RUN_CMD=("$QEMU_BIN")
    fi
    echo "[*] Modo cross-bootstrap ativo via: ${RUN_CMD[*]}"
fi

link_elf() {
    local ll_file="$1"
    local out_bin="$2"
    clang --target="$TRIPLE" -fuse-ld=lld -O2 \
        -Wno-deprecated-declarations -Wno-override-module \
        -o "$out_bin" "$ll_file" \
        -L"${DIST_BASE}/lib" -lfluxrt -lm -lpthread -ldl
}

compile_stage() {
    local compiler_bin="$1"
    local out_prefix="$2"
    rm -f "${out_prefix}" "${out_prefix}.ll"
    ${RUN_CMD[@]+"${RUN_CMD[@]}"} "$compiler_bin" --no-run --target llvm --emit-llvm \
        --arch "$ARCH" --target-triple "$TRIPLE" \
        -o "$out_prefix" src/main.flux >/dev/null 2>&1 || true
    if [ ! -f "${out_prefix}.ll" ]; then
        echo "[ERRO] Falha ao emitir LLVM IR: ${out_prefix}.ll (compilador: ${compiler_bin})"
        exit 1
    fi
    link_elf "${out_prefix}.ll" "${out_prefix}"
}

mkdir -p "${DIST_BASE}/bin" "${DIST_BASE}/lib" \
         "${DIST_BASE}/bootstrap/seed/bin" \
         "${DIST_BASE}/bootstrap/seed/lib" \
         "${DIST_BASE}/bootstrap/seed/ir" \
         "${INTER_DIR}" "${LKG_DIR}/prev" "${LKG_DIR}/last-good"

# 0. Snapshot Pre-Build para Contingencia (--prev)
[ -f "${DIST_BASE}/bin/fluxc" ] && cp -f "${DIST_BASE}/bin/fluxc" "${LKG_DIR}/prev/fluxc"
[ -f "${DIST_BASE}/bin/fluxvm" ] && cp -f "${DIST_BASE}/bin/fluxvm" "${LKG_DIR}/prev/fluxvm"

# 1. Boot-0: Runtime Rust da arquitetura alvo -> distrib/<dist>/lib/libfluxrt.a
echo "[+] [Boot-0] Compilando Runtime Rust (${ARCH})..."
bash "${ROOT_DIR}/scripts/build_runtime.sh" "${ARCH}"

# 2. Boot-0.5: Preparacao do Compilador Base (Stage 1) em distrib/<dist>/bin/fluxc
FLUXC_BIN="${DIST_BASE}/bin/fluxc"
if [ ! -f "${FLUXC_BIN}" ]; then
    if [ -f "${DIST_BASE}/bootstrap/seed/bin/fluxc" ]; then
        echo "[+] [Boot-0.5] Restaurando semente distrib/${DIST_REL}/bootstrap/seed/bin/fluxc..."
        cp -f "${DIST_BASE}/bootstrap/seed/bin/fluxc" "${FLUXC_BIN}"
        chmod +x "${FLUXC_BIN}"
    elif [ -f "${DIST_BASE}/bootstrap/seed/ir/stage1.ll" ]; then
        echo "[+] [Boot-0.5] Linkando distrib/${DIST_REL}/bin/fluxc a partir de bootstrap/seed/ir/stage1.ll..."
        link_elf "${DIST_BASE}/bootstrap/seed/ir/stage1.ll" "${FLUXC_BIN}"
    elif [ "$HOST_ARCH" = "x86_64" ] && [ -f "${ROOT_DIR}/distrib/x86_64/linux/bin/fluxc" ]; then
        echo "[+] [Boot-0.5] Gerando semente ${ARCH} via distrib/x86_64/linux/bin/fluxc..."
        rm -f "${INTER_DIR}/stage1.ll"
        "${ROOT_DIR}/distrib/x86_64/linux/bin/fluxc" --no-run --target llvm --emit-llvm \
            --arch "$ARCH" --target-triple "$TRIPLE" \
            -o "${INTER_DIR}/stage1" src/main.flux >/dev/null 2>&1 || true
        [ -f "${INTER_DIR}/stage1.ll" ] || { echo "[ERRO] Falha ao gerar ${INTER_DIR}/stage1.ll"; exit 1; }
        link_elf "${INTER_DIR}/stage1.ll" "${FLUXC_BIN}"
    elif [ -f "${ROOT_DIR}/bin/fluxc.exe" ]; then
        echo "[+] [Boot-0.5] Gerando semente ${ARCH} via bin/fluxc.exe (somente leitura)..."
        rm -f "${INTER_DIR}/stage1.ll"
        "${ROOT_DIR}/bin/fluxc.exe" --no-run --target llvm --emit-llvm \
            --arch "$ARCH" --target-triple "$TRIPLE" \
            -o "${INTER_DIR}/stage1" src/main.flux >/dev/null 2>&1 || true
        [ -f "${INTER_DIR}/stage1.ll" ] || { echo "[ERRO] Falha ao gerar ${INTER_DIR}/stage1.ll"; exit 1; }
        link_elf "${INTER_DIR}/stage1.ll" "${FLUXC_BIN}"
    else
        echo "[ERRO] Nenhum compilador semente encontrado para ${ARCH}."
        echo "Execute primeiro: bash scripts/cross_populate_wsl.sh ${ARCH}"
        exit 1
    fi
fi

# 3. Boot-1: Autonomia
echo "[+] [Boot-1] Verificando autonomia de distrib/${DIST_REL}/bin/fluxc..."
${RUN_CMD[@]+"${RUN_CMD[@]}"} "${FLUXC_BIN}" --version > /dev/null
${RUN_CMD[@]+"${RUN_CMD[@]}"} "${FLUXC_BIN}" -v > /dev/null
${RUN_CMD[@]+"${RUN_CMD[@]}"} "${FLUXC_BIN}" --explain E0001 > /dev/null
echo "[OK] Portao Boot-1 Aprovado (${ARCH})."

# 4. Boot-2: Certificacao de Fixpoint (Stage 1 -> Stage 2 -> Stage 3)
echo "[+] [Boot-2] Iniciando Certificacao de Fixpoint (${ARCH})..."
rm -f "${INTER_DIR}"/stage2* "${INTER_DIR}"/stage3* "${INTER_DIR}"/stage4*

echo "    [*] Compilando Stage 2 (${ARCH})..."
compile_stage "${FLUXC_BIN}" "${INTER_DIR}/stage2"

echo "    [*] Compilando Stage 3 (${ARCH}) com Stage 2..."
compile_stage "${INTER_DIR}/stage2" "${INTER_DIR}/stage3"

PROMOTE_BIN="${INTER_DIR}/stage2"
PROMOTE_LL="${INTER_DIR}/stage2.ll"
if cmp -s "${INTER_DIR}/stage2.ll" "${INTER_DIR}/stage3.ll"; then
    echo "=============================================================================="
    echo "[SUCESSO] FIXPOINT DETERMINISTICO ATINGIDO (${ARCH}: stage2.ll == stage3.ll)!"
    echo "=============================================================================="
else
    echo "[!] stage2.ll difere de stage3.ll (evolucao no gerador LLVM IR)."
    echo "[*] Executando Stage 3 -> Stage 4 para certificar fixpoint da nova geracao..."
    compile_stage "${INTER_DIR}/stage3" "${INTER_DIR}/stage4"
    if cmp -s "${INTER_DIR}/stage3.ll" "${INTER_DIR}/stage4.ll"; then
        echo "=============================================================================="
        echo "[SUCESSO] FIXPOINT DETERMINISTICO ATINGIDO (${ARCH}: stage3.ll == stage4.ll)!"
        echo "=============================================================================="
        PROMOTE_BIN="${INTER_DIR}/stage3"
        PROMOTE_LL="${INTER_DIR}/stage3.ll"
    else
        echo "[ERRO] DIVERGENCIA DETECTADA entre stage3.ll e stage4.ll (${ARCH})."
        exit 1
    fi
fi

cp -f "${PROMOTE_BIN}" "${FLUXC_BIN}"
chmod +x "${FLUXC_BIN}"
cp -f "${FLUXC_BIN}" "${LKG_DIR}/last-good/fluxc"

# 5. Atualizar distrib/<dist>/bootstrap/seed/
cp -f "${PROMOTE_LL}" "${DIST_BASE}/bootstrap/seed/ir/stage1.ll"
cp -f "${DIST_BASE}/lib/libfluxrt.a" "${DIST_BASE}/bootstrap/seed/lib/libfluxrt.a"
cp -f "${DIST_BASE}/bin/fluxc" "${DIST_BASE}/bootstrap/seed/bin/fluxc"
[ -f "${DIST_BASE}/bin/fluxvm" ] && cp -f "${DIST_BASE}/bin/fluxvm" "${DIST_BASE}/bootstrap/seed/bin/fluxvm"

echo "=============================================================================="
echo "[TheFlux] BOOTSTRAPPING ${ARCH} CONCLUIDO EM distrib/${DIST_REL}/!"
echo "=============================================================================="
