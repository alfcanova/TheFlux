#!/usr/bin/env bash
set -euo pipefail

usage() {
    cat << 'EOF'
Uso: bash scripts/rollback_bootstrap.sh <ARQUITETURA> <--prev | --last-good | --golden>

Restaura o compilador Linux (fluxc e fluxvm) dentro de distrib/<dist>/bin/
a partir de snapshots de seguranca isolados por arquitetura (sem alterar bin/ ou lib/ do Windows):

Arquiteturas suportadas:
  x86_64        -> distrib/x86_64/linux/
  aarch64       -> distrib/aarch64/
  riscv64       -> distrib/riscv64/

Niveis de rollback:
  --prev        Restaura a versao imediatamente anterior ao ultimo build (build/lkg/<arch>/prev/)
  --last-good   Restaura o ultimo compilador aprovado em fixpoint (build/lkg/<arch>/last-good/)
  --golden      Restaura a semente base de distrib/<dist>/bootstrap/seed/

Opcoes:
  -h, --help    Exibe esta mensagem de ajuda e sai

Exemplos:
  bash scripts/rollback_bootstrap.sh x86_64 --last-good
  bash scripts/rollback_bootstrap.sh aarch64 --prev
  bash scripts/rollback_bootstrap.sh riscv64 --golden
EOF
}

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ] || [ "${2:-}" = "-h" ] || [ "${2:-}" = "--help" ]; then
    usage
    exit 0
fi

if [ "$#" -lt 2 ]; then
    echo "[ERRO] Informe <ARQUITETURA> e o nivel de rollback (--prev | --last-good | --golden)."
    echo ""
    usage
    exit 1
fi

ARCH="$1"
TARGET_TIER="$2"

case "$ARCH" in
    x86_64)  DIST_REL="x86_64/linux" ;;
    aarch64) DIST_REL="aarch64" ;;
    riscv64) DIST_REL="riscv64" ;;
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
LKG_DIR="${ROOT_DIR}/build/lkg/${ARCH}"

echo "=============================================================================="
echo "[TheFlux] Rollback Transacional Linux (${ARCH} -> distrib/${DIST_REL})"
echo "=============================================================================="

mkdir -p "${DIST_BASE}/bin" "${DIST_BASE}/lib"

case "${TARGET_TIER}" in
    --prev)
        echo "[*] Restaurando --prev (build/lkg/${ARCH}/prev/)..."
        if [ ! -f "${LKG_DIR}/prev/fluxc" ]; then
            echo "[ERRO] Snapshot build/lkg/${ARCH}/prev/fluxc nao encontrado!"
            exit 1
        fi
        cp -f "${LKG_DIR}/prev/fluxc" "${DIST_BASE}/bin/fluxc"
        chmod +x "${DIST_BASE}/bin/fluxc"
        if [ -f "${LKG_DIR}/prev/fluxvm" ]; then
            cp -f "${LKG_DIR}/prev/fluxvm" "${DIST_BASE}/bin/fluxvm"
            chmod +x "${DIST_BASE}/bin/fluxvm"
        fi
        echo "[OK] Rollback --prev concluido em distrib/${DIST_REL}/bin/!"
        ;;
    --last-good)
        echo "[*] Restaurando --last-good (build/lkg/${ARCH}/last-good/)..."
        if [ ! -f "${LKG_DIR}/last-good/fluxc" ]; then
            echo "[ERRO] Snapshot build/lkg/${ARCH}/last-good/fluxc nao encontrado!"
            exit 1
        fi
        cp -f "${LKG_DIR}/last-good/fluxc" "${DIST_BASE}/bin/fluxc"
        chmod +x "${DIST_BASE}/bin/fluxc"
        if [ -f "${LKG_DIR}/last-good/fluxvm" ]; then
            cp -f "${LKG_DIR}/last-good/fluxvm" "${DIST_BASE}/bin/fluxvm"
            chmod +x "${DIST_BASE}/bin/fluxvm"
        fi
        echo "[OK] Rollback --last-good concluido em distrib/${DIST_REL}/bin/!"
        ;;
    --golden)
        echo "[*] Restaurando --golden (distrib/${DIST_REL}/bootstrap/seed/)..."
        if [ ! -f "${DIST_BASE}/bootstrap/seed/bin/fluxc" ]; then
            echo "[ERRO] Semente distrib/${DIST_REL}/bootstrap/seed/bin/fluxc nao encontrada!"
            exit 1
        fi
        cp -f "${DIST_BASE}/bootstrap/seed/bin/fluxc" "${DIST_BASE}/bin/fluxc"
        chmod +x "${DIST_BASE}/bin/fluxc"
        if [ -f "${DIST_BASE}/bootstrap/seed/bin/fluxvm" ]; then
            cp -f "${DIST_BASE}/bootstrap/seed/bin/fluxvm" "${DIST_BASE}/bin/fluxvm"
            chmod +x "${DIST_BASE}/bin/fluxvm"
        fi
        if [ -f "${DIST_BASE}/bootstrap/seed/lib/libfluxrt.a" ]; then
            cp -f "${DIST_BASE}/bootstrap/seed/lib/libfluxrt.a" "${DIST_BASE}/lib/libfluxrt.a"
        fi
        echo "[OK] Rollback --golden concluido em distrib/${DIST_REL}/!"
        ;;
    *)
        echo "[ERRO] Nivel de rollback desconhecido: '${TARGET_TIER}'."
        usage
        exit 1
        ;;
esac
