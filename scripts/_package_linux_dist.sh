#!/usr/bin/env bash
set -euo pipefail

# Helper compartilhado pelos scripts de distribuicao Linux (x86_64, aarch64, riscv64)

usage() {
    cat << 'EOF'
Uso: bash scripts/_package_linux_dist.sh <cross_key> <arch_name> <stage_rel> [--skip-build]

Script interno compartilhado pelos empacotadores de distribuicao Linux:
  - scripts/populate_distrib_x86_64.sh
  - scripts/populate_distrib_aarch64.sh
  - scripts/populate_distrib_riscv64.sh

Argumentos:
  <cross_key>    Alvo repassado a cross_populate_wsl.sh (x86_64 | aarch64 | riscv64)
  <arch_name>    Arquitetura padronizada do pacote      (x86_64 | aarch64 | riscv64)
  <stage_rel>    Subdiretorio de origem em distrib/     (x86_64/linux | aarch64 | riscv64)
  --skip-build   Pula o cross-build e apenas empacota os binarios ja presentes
  -h, --help     Exibe esta mensagem de ajuda e sai

Exemplo:
  bash scripts/_package_linux_dist.sh x86_64 x86_64 x86_64/linux --skip-build
EOF
}

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ] || [ "$#" -lt 3 ]; then
    usage
    [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ] && exit 0
    exit 1
fi

CROSS_KEY="$1"
ARCH_NAME="$2"
STAGE_REL="$3"
SKIP_BUILD="${4:-}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT_DIR"

if [ "$SKIP_BUILD" != "--skip-build" ]; then
    bash "$ROOT_DIR/scripts/cross_populate_wsl.sh" "$CROSS_KEY"
fi

FLUX_VER="$(tr -d ' \t\r\n' < "$ROOT_DIR/src/version.md")"
PKG_NAME="flux-${FLUX_VER}"
SRC_BASE="$ROOT_DIR/distrib/$STAGE_REL"
DIST_STAGE="$SRC_BASE/$PKG_NAME"
TAR_NAME="flux-${FLUX_VER}_${ARCH_NAME}_linux.tar.gz"
TAR_PATH="$ROOT_DIR/distrib/$ARCH_NAME/$TAR_NAME"

mkdir -p "$ROOT_DIR/distrib/$ARCH_NAME"
rm -rf "$DIST_STAGE"
mkdir -p "$DIST_STAGE/bin" "$DIST_STAGE/lib" "$DIST_STAGE/stdlib" \
         "$DIST_STAGE/web_wasm" "$DIST_STAGE/docs/pt_BR" "$DIST_STAGE/docs/en" \
         "$DIST_STAGE/examples/Canon" "$DIST_STAGE/examples/NumericalRecipes" "$DIST_STAGE/examples/ScientificAlgorithms"

if [ -d "$SRC_BASE/bin" ]; then
    cp -a "$SRC_BASE/bin/." "$DIST_STAGE/bin/"
    chmod +x "$DIST_STAGE/bin/"* 2>/dev/null || true
fi
if [ -d "$SRC_BASE/lib" ]; then
    cp -a "$SRC_BASE/lib/." "$DIST_STAGE/lib/"
fi

cp -a "$ROOT_DIR/stdlib/." "$DIST_STAGE/stdlib/"
if [ -d "$ROOT_DIR/runtime/include" ]; then
    mkdir -p "$DIST_STAGE/runtime/include"
    cp -a "$ROOT_DIR/runtime/include/." "$DIST_STAGE/runtime/include/"
fi
cp -a "$ROOT_DIR/web_wasm/." "$DIST_STAGE/web_wasm/"
cp -a "$ROOT_DIR/docs/pt_BR/." "$DIST_STAGE/docs/pt_BR/"
cp -a "$ROOT_DIR/docs/en/." "$DIST_STAGE/docs/en/"
cp -a "$ROOT_DIR/examples/Canon/." "$DIST_STAGE/examples/Canon/"
cp -a "$ROOT_DIR/examples/NumericalRecipes/." "$DIST_STAGE/examples/NumericalRecipes/"
cp -a "$ROOT_DIR/examples/ScientificAlgorithms/." "$DIST_STAGE/examples/ScientificAlgorithms/"

cp -f "$ROOT_DIR/src/version.md" "$DIST_STAGE/version.txt"
[ -f "$ROOT_DIR/README.md" ] && cp -f "$ROOT_DIR/README.md" "$DIST_STAGE/"
[ -f "$ROOT_DIR/LICENSE" ] && cp -f "$ROOT_DIR/LICENSE" "$DIST_STAGE/"

cat > "$DIST_STAGE/env.sh" << 'EOF'
#!/usr/bin/env bash
FLUX_HOME="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export FLUX_HOME
export PATH="$FLUX_HOME/bin:$PATH"
echo "[TheFlux] FLUX_HOME=$FLUX_HOME"
EOF
chmod +x "$DIST_STAGE/env.sh"

cat > "$DIST_STAGE/INSTALL.txt" << EOF
TheFlux ${FLUX_VER} (${ARCH_NAME} Linux)
============================================
1. Execute: source ./env.sh
2. Para compilar com --target vm / --target was: nao precisa de dependencias extras.
   Execute bytecode FLXB v2 com: fluxvm app.fvmbc (ou ative servico systemd com: fluxvm --service install [--user]).
3. Para compilar com --target llvm: instale clang + libc6-dev.
   Exemplo: fluxc --target llvm -o meu_app app.flux
EOF

rm -f "$TAR_PATH" "${TAR_PATH}.sha256"
tar -C "$SRC_BASE" -czf "$TAR_PATH" "$PKG_NAME"
(cd "$(dirname "$TAR_PATH")" && sha256sum "$TAR_NAME" > "${TAR_NAME}.sha256")
rm -rf "$DIST_STAGE"

echo "[OK] Pacote gerado: $TAR_PATH"
echo "[OK] Checksum     : ${TAR_PATH}.sha256"
