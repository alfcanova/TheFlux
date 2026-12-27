#!/usr/bin/env bash
set -e

echo "=============================================================================="
echo "[TheFlux] Pipeline de Bootstrapping 100% Nativo (Marco M5)"
echo "=============================================================================="

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${ROOT_DIR}"

if ! command -v clang &> /dev/null; then
    echo "[ERRO] clang nao encontrado no PATH."
    exit 1
fi

if ! command -v llvm-ar &> /dev/null; then
    echo "[ERRO] llvm-ar nao encontrado no PATH."
    exit 1
fi

# 0. Snapshot Pre-Build para Contingencia (--prev)
mkdir -p build/lkg/prev
[ -f "bin/fluxc" ] && cp -f bin/fluxc build/lkg/prev/
[ -f "bin/fluxc.exe" ] && cp -f bin/fluxc.exe build/lkg/prev/
[ -f "bin/fluxvm" ] && cp -f bin/fluxvm build/lkg/prev/
[ -f "bin/fluxvm.exe" ] && cp -f bin/fluxvm.exe build/lkg/prev/

# 1. Boot-0: Runtime
echo "[+] [Boot-0] Compilando Runtime Modular C..."
bash scripts/build_runtime.sh

# 2. Boot-0.5: Preparacao do Compilador Base
mkdir -p build/intermediates bin lib
if [ ! -f "bin/fluxc" ] && [ ! -f "bin/fluxc.exe" ]; then
    if [ -f "build/intermediates/stage1.ll" ]; then
        echo "[+] [Boot-0.5] Linkando bin/fluxc a partir de stage1.ll..."
        clang -O2 -Wno-deprecated-declarations -Wno-override-module -o bin/fluxc.exe build/intermediates/stage1.ll -Llib -lfluxrt -lm
    fi
fi

FLUXC_BIN="./bin/fluxc.exe"
[ -f "./bin/fluxc" ] && FLUXC_BIN="./bin/fluxc"

# 3. Boot-1: Autonomia
echo "[+] [Boot-1] Verificando autonomia de ${FLUXC_BIN}..."
${FLUXC_BIN} --version > /dev/null
${FLUXC_BIN} -v > /dev/null
${FLUXC_BIN} --explain E0001 > /dev/null
echo "[OK] Portao Boot-1 Aprovado."

# 4. Boot-2: Fixpoint
echo "[+] [Boot-2] Iniciando Certificacao de Fixpoint..."
rm -f build/intermediates/stage2.* build/intermediates/stage3.* build/intermediates/stage4.*
${FLUXC_BIN} --no-run --target llvm -o build/intermediates/stage2 src/main.flux

STAGE2_BIN="./build/intermediates/stage2.exe"
[ -f "./build/intermediates/stage2" ] && STAGE2_BIN="./build/intermediates/stage2"

${STAGE2_BIN} --no-run --target llvm -o build/intermediates/stage3 src/main.flux

STAGE3_BIN="./build/intermediates/stage3.exe"
[ -f "./build/intermediates/stage3" ] && STAGE3_BIN="./build/intermediates/stage3"

PROMOTE_BIN="${STAGE2_BIN}"
if cmp -s build/intermediates/stage2.ll build/intermediates/stage3.ll; then
    echo "=============================================================================="
    echo "[SUCESSO] FIXPOINT DETERMINISTICO ATINGIDO (stage2.ll == stage3.ll)!"
    echo "=============================================================================="
else
    echo "[!] stage2.ll (Stage 1 anterior) difere de stage3.ll (evolucao no gerador LLVM IR)."
    echo "[*] Executando Stage 3 -> Stage 4 para certificar fixpoint da nova geracao..."
    ${STAGE3_BIN} --no-run --target llvm -o build/intermediates/stage4 src/main.flux
    if cmp -s build/intermediates/stage3.ll build/intermediates/stage4.ll; then
        echo "=============================================================================="
        echo "[SUCESSO] FIXPOINT DETERMINISTICO ATINGIDO (stage3.ll == stage4.ll)!"
        echo "=============================================================================="
        PROMOTE_BIN="${STAGE3_BIN}"
    else
        echo "[ERRO] DIVERGENCIA DETECTADA entre stage3.ll e stage4.ll."
        exit 1
    fi
fi

cp -f "${PROMOTE_BIN}" "${FLUXC_BIN}"
mkdir -p build/lkg/last-good
cp -f "${FLUXC_BIN}" build/lkg/last-good/

# 5. FluxVM
echo "[+] Compilando bin/fluxvm..."
clang -O3 -Wno-deprecated-declarations -Iruntime -Iruntime/fvm \
    runtime/fvm/fvm_arena.c runtime/fvm/fvm_parser.c runtime/fvm/fvm_core.c runtime/fvm/fvm_main.c runtime/flux_service.c \
    -o bin/fluxvm.exe
cp -f bin/fluxvm.exe build/lkg/last-good/ 2>/dev/null || true

echo "=============================================================================="
echo "[TheFlux] BOOTSTRAPPING CONCLUIDO COM EXITO 100% NATIVO (MARCO M5)!"
echo "=============================================================================="
