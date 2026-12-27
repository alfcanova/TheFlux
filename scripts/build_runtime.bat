@echo off
setlocal enabledelayedexpansion

echo ==============================================================================
echo [TheFlux] Compilando Runtime Modular C para lib/libfluxrt.a (Marco M1)
echo ==============================================================================

if not exist "build\runtime" mkdir "build\runtime"
if not exist "lib" mkdir "lib"

set CFLAGS=-O2 -Wno-deprecated-declarations -Wno-override-module -Iruntime/include

del /q /f build\runtime\*.o 2>nul

echo [+] Compilando modulos C em runtime/src...
clang %CFLAGS% -c runtime/src/core/*.c
if errorlevel 1 goto fail
clang %CFLAGS% -c runtime/src/memory/*.c
if errorlevel 1 goto fail
clang %CFLAGS% -c runtime/src/strings/*.c
if errorlevel 1 goto fail
clang %CFLAGS% -c runtime/src/collections/*.c
if errorlevel 1 goto fail
clang %CFLAGS% -c runtime/src/io/*.c
if errorlevel 1 goto fail
clang %CFLAGS% -c runtime/src/sys/*.c
if errorlevel 1 goto fail
clang %CFLAGS% -c runtime/src/intrinsics/*.c
if errorlevel 1 goto fail

move /y *.o build\runtime\ >nul 2>&1

echo [+] Empacotando biblioteca estatica lib/libfluxrt.a com llvm-ar...
llvm-ar rcs lib\libfluxrt.a build\runtime\*.o
if errorlevel 1 goto fail

copy /y lib\libfluxrt.a lib\fluxrt.lib >nul 2>&1

echo ==============================================================================
echo [OK] Sucesso! lib/libfluxrt.a e lib/fluxrt.lib gerados com exito.
echo ==============================================================================
if /i "%~1"=="test" (
    echo [+] Compilando e executando runtime/tests/test_libfluxrt.c...
    clang -O2 -Iruntime/include runtime/tests/test_libfluxrt.c -Llib -lfluxrt -ladvapi32 -lws2_32 -lkernel32 -o build\test_libfluxrt.exe
    if errorlevel 1 goto fail
    build\test_libfluxrt.exe
    if errorlevel 1 goto fail
)
exit /b 0

:fail
echo ==============================================================================
echo [ERRO] Falha durante a compilacao do runtime modular.
echo ==============================================================================
exit /b 1
