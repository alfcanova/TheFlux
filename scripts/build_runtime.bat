@echo off
setlocal enabledelayedexpansion

set "ARCH_DIR=x86_64"
set "DIST_DIR=x86_64"
if /i "%~1"=="aarch64" ( set "ARCH_DIR=aarch64" & set "DIST_DIR=aarch64" )
if /i "%~1"=="riscv64" ( set "ARCH_DIR=riscv64" & set "DIST_DIR=riscv64" )

echo ==============================================================================
echo [TheFlux] Compilando Runtime Modular Rust/C para lib\libfluxrt.a
echo ==============================================================================

if not exist "build\runtime" mkdir "build\runtime"
if not exist "lib" mkdir "lib"

echo [+] Compilando crate Rust fluxrt (release, +crt-static)...
cargo build --manifest-path runtime\Cargo.toml --release -p fluxrt
if errorlevel 1 goto fail

set "RS_LIB=runtime\target\release\fluxrt.lib"
if not exist "%RS_LIB%" (
    echo [ERRO] %RS_LIB% nao encontrado apos cargo build.
    goto fail
)

set CFLAGS=-O2 -Wno-deprecated-declarations -Wno-override-module -Iruntime/include
del /q /f build\runtime\*.o 2>nul

set "HAS_C_OBJS=0"
for %%d in (core memory strings collections io sys intrinsics) do (
    if exist "runtime\src\%%d\*.c" (
        echo [+] Compilando modulos C restantes em runtime\src\%%d...
        clang %CFLAGS% -c runtime/src/%%d/*.c
        if errorlevel 1 goto fail
        set "HAS_C_OBJS=1"
    )
)
if exist "runtime\src\sys\arch\%ARCH_DIR%\*.c" (
    echo [+] Compilando modulos C de arquitetura em runtime\src\sys\arch\%ARCH_DIR%...
    clang %CFLAGS% -c runtime/src/sys/arch/%ARCH_DIR%/*.c
    if errorlevel 1 goto fail
    set "HAS_C_OBJS=1"
)

if "!HAS_C_OBJS!"=="1" (
    move /y *.o build\runtime\ >nul 2>&1
    echo [+] Empacotando biblioteca estatica hibrida Rust+C em lib\libfluxrt.a...
    del /q /f lib\libfluxrt.a 2>nul
    (
        echo CREATE lib/libfluxrt.a
        echo ADDLIB runtime/target/release/fluxrt.lib
        for %%o in (build\runtime\*.o) do (
            set "OBJ=%%o"
            echo ADDMOD !OBJ:\=/!
        )
        echo SAVE
        echo END
    ) > build\runtime\merge_fluxrt.mri
    llvm-ar -M < build\runtime\merge_fluxrt.mri
    if errorlevel 1 goto fail
) else (
    echo [+] Copiando biblioteca estatica 100%% Rust para lib\libfluxrt.a...
    copy /y "%RS_LIB%" lib\libfluxrt.a >nul
    if errorlevel 1 goto fail
)

copy /y lib\libfluxrt.a lib\fluxrt.lib >nul 2>&1

echo ==============================================================================
echo [OK] Sucesso! lib\libfluxrt.a e lib\fluxrt.lib gerados com exito.
echo ==============================================================================
if /i "%~1"=="test" (
    echo [+] Executando cargo test no workspace Rust...
    cargo test --manifest-path runtime\Cargo.toml --workspace
    if errorlevel 1 goto fail
    if exist "runtime\tests\test_libfluxrt.c" (
        echo [+] Compilando e executando runtime/tests/test_libfluxrt.c...
        clang -O2 -Iruntime/include runtime/tests/test_libfluxrt.c -Llib -lfluxrt -ladvapi32 -lws2_32 -lkernel32 -lntdll -luserenv -ldbghelp -luser32 -lgdi32 -o build\test_libfluxrt.exe
        if errorlevel 1 goto fail
        build\test_libfluxrt.exe
        if errorlevel 1 goto fail
    )
)
exit /b 0

:fail
echo ==============================================================================
echo [ERRO] Falha durante a compilacao do runtime modular.
echo ==============================================================================
exit /b 1
