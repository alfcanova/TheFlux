@echo off
setlocal enabledelayedexpansion

set "ARCH_DIR=x86_64"
set "DIST_DIR=x86_64"
if /i "%~1"=="aarch64" ( set "ARCH_DIR=aarch64" & set "DIST_DIR=aarch64" )
if /i "%~1"=="riscv64" ( set "ARCH_DIR=riscv64" & set "DIST_DIR=riscv64" )

echo ==============================================================================
echo [TheFlux] Compilando Runtime Rust para lib\libfluxrt.a
echo ==============================================================================

if not exist "lib" mkdir "lib"

echo [+] Compilando crate Rust fluxrt (release, +crt-static)...
cargo build --manifest-path runtime\Cargo.toml --release -p fluxrt
if errorlevel 1 goto fail

set "RS_LIB=runtime\target\release\fluxrt.lib"
if not exist "%RS_LIB%" (
    echo [ERRO] %RS_LIB% nao encontrado apos cargo build.
    goto fail
)

echo [+] Copiando biblioteca estatica 100%% Rust para lib\libfluxrt.a...
copy /y "%RS_LIB%" lib\libfluxrt.a >nul
if errorlevel 1 goto fail
copy /y lib\libfluxrt.a lib\fluxrt.lib >nul 2>&1

echo ==============================================================================
echo [OK] Sucesso! lib\libfluxrt.a e lib\fluxrt.lib gerados com exito.
echo ==============================================================================
if /i "%~1"=="test" (
    echo [+] Executando cargo test no workspace Rust...
    cargo test --manifest-path runtime\Cargo.toml --workspace
    if errorlevel 1 goto fail
    if exist "scripts\verify_abi_symbols.py" (
        python scripts\verify_abi_symbols.py lib\libfluxrt.a
        if errorlevel 1 goto fail
    )
)
exit /b 0

:fail
echo ==============================================================================
echo [ERRO] Falha durante a compilacao do runtime modular.
echo ==============================================================================
exit /b 1
