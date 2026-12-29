@echo off
setlocal enabledelayedexpansion

cd /d "%~dp0\.."

set "SKIP_BUILD=0"
if /i "%~1"=="--skip-build" set "SKIP_BUILD=1"

if "%SKIP_BUILD%"=="0" (
    echo [+] Etapa 1/4: Compilando runtime C x86_64...
    call scripts\build_runtime.bat x86_64
    if errorlevel 1 exit /b 1

    echo [+] Etapa 2/4: Executando bootstrap x86_64...
    call scripts\bootstrap.bat
    if errorlevel 1 exit /b 1

    echo [+] Etapa 3/4: Compilando ferramentas x86_64...
    call scripts\build_tools.bat
    if errorlevel 1 exit /b 1
)

set /p FLUX_VER=<src\version.md
set "FLUX_VER=%FLUX_VER: =%"
set "PKG_NAME=flux-%FLUX_VER%"
set "DIST_STAGE=distrib\x86_64\windows\%PKG_NAME%"
set "ZIP_PATH=distrib\x86_64\flux-%FLUX_VER%_x86_64_windows.zip"

echo ==============================================================================
echo [TheFlux] Empacotando distribuicao x86_64 Windows: %ZIP_PATH%
echo ==============================================================================

if not exist "bin\fluxc.exe" (
    echo [ERRO] bin\fluxc.exe nao encontrado.
    exit /b 1
)

if exist "%DIST_STAGE%" rmdir /s /q "%DIST_STAGE%"
mkdir "%DIST_STAGE%\bin" "%DIST_STAGE%\lib" "%DIST_STAGE%\stdlib" "%DIST_STAGE%\web_wasm" "%DIST_STAGE%\docs\pt_BR" "%DIST_STAGE%\docs\en" "%DIST_STAGE%\examples\Canon" "%DIST_STAGE%\examples\NumericalRecipes" "%DIST_STAGE%\examples\ScientificAlgorithms"

xcopy /e /i /q /y "bin\*" "%DIST_STAGE%\bin\" >nul
xcopy /e /i /q /y "lib\*" "%DIST_STAGE%\lib\" >nul
copy /y "lib\*.dll" "%DIST_STAGE%\bin\" >nul 2>&1
xcopy /e /i /q /y "stdlib\*" "%DIST_STAGE%\stdlib\" >nul
if exist "runtime\include\*" (
    mkdir "%DIST_STAGE%\runtime\include"
    xcopy /e /i /q /y "runtime\include\*" "%DIST_STAGE%\runtime\include\" >nul
)
xcopy /e /i /q /y "web_wasm\*" "%DIST_STAGE%\web_wasm\" >nul
xcopy /e /i /q /y "docs\pt_BR\*" "%DIST_STAGE%\docs\pt_BR\" >nul
xcopy /e /i /q /y "docs\en\*" "%DIST_STAGE%\docs\en\" >nul
xcopy /e /i /q /y "examples\Canon\*" "%DIST_STAGE%\examples\Canon\" >nul
xcopy /e /i /q /y "examples\NumericalRecipes\*" "%DIST_STAGE%\examples\NumericalRecipes\" >nul
xcopy /e /i /q /y "examples\ScientificAlgorithms\*" "%DIST_STAGE%\examples\ScientificAlgorithms\" >nul

copy /y "src\version.md" "%DIST_STAGE%\version.txt" >nul
if exist "README.md" copy /y "README.md" "%DIST_STAGE%\" >nul
if exist "LICENSE" copy /y "LICENSE" "%DIST_STAGE%\" >nul

(
    echo @echo off
    echo set "FLUX_HOME=%%~dp0"
    echo if "%%FLUX_HOME:~-1%%"=="\" set "FLUX_HOME=%%FLUX_HOME:~0,-1%%"
    echo set "PATH=%%FLUX_HOME%%\bin;%%PATH%%"
    echo echo [TheFlux] FLUX_HOME=%%FLUX_HOME%%
) > "%DIST_STAGE%\env.bat"

(
    echo TheFlux %FLUX_VER% - x86_64 Windows
    echo ============================================
    echo 1. Execute env.bat para configurar FLUX_HOME e PATH na sessao atual.
    echo 2. Para compilar com --target vm / --target was: nao precisa de dependencias extras.
    echo    Execute bytecode FLXB v2 com: fluxvm app.fvmbc (ou ative servico com: fluxvm --daemon / --service install).
    echo 3. Para compilar com --target llvm: tenha LLVM/Clang + MSVC Build Tools no PATH.
    echo    Exemplo: fluxc --target llvm -o meu_app app.flux
) > "%DIST_STAGE%\INSTALL.txt"

if exist "%ZIP_PATH%" del /f /q "%ZIP_PATH%"
python -B -c "import os, zipfile, hashlib; zpath=r'%ZIP_PATH%'; stage=r'%DIST_STAGE%'; base=os.path.dirname(stage); zf=zipfile.ZipFile(zpath,'w',zipfile.ZIP_DEFLATED); [zf.write(os.path.join(r,f), os.path.relpath(os.path.join(r,f), base)) for r,_,fs in os.walk(stage) for f in fs]; zf.close(); h=hashlib.sha256(open(zpath,'rb').read()).hexdigest(); open(zpath+'.sha256','w',encoding='utf-8').write(h+'  '+os.path.basename(zpath)+'\n'); print('SHA256:', h)"
if errorlevel 1 exit /b 1

if exist "%DIST_STAGE%" rmdir /s /q "%DIST_STAGE%"
echo [OK] Pacote gerado: %ZIP_PATH%
echo [OK] Checksum     : %ZIP_PATH%.sha256
exit /b 0
