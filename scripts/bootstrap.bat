@echo off
setlocal enabledelayedexpansion

echo ==============================================================================
echo [TheFlux] Pipeline de Bootstrapping 100%% Nativo (Marco M5)
echo ==============================================================================

cd /d "%~dp0\.."

:: 0. Snapshot Pre-Build para Contingencia (--prev)
if not exist "build\lkg\prev" mkdir "build\lkg\prev"
if exist "bin\fluxc.exe" copy /y "bin\fluxc.exe" "build\lkg\prev\fluxc.exe" >nul 2>&1
if exist "bin\fluxvm.exe" copy /y "bin\fluxvm.exe" "build\lkg\prev\fluxvm.exe" >nul 2>&1

:: 1. Verificacao de Ferramentas Nativas (Clang e LLVM-AR)
where clang >nul 2>&1
if errorlevel 1 (
    echo [ERRO] Clang nao encontrado no PATH. Instale o LLVM 18+ para continuar.
    exit /b 1
)
where llvm-ar >nul 2>&1
if errorlevel 1 (
    echo [ERRO] llvm-ar nao encontrado no PATH. Instale o LLVM 18+ para continuar.
    exit /b 1
)

:: 2. Portao Boot-0: Compilacao da Runtime Modular C
echo [+] [Boot-0] Compilando Runtime Modular C (libfluxrt.a)...
call scripts\build_runtime.bat
if errorlevel 1 (
    echo [ERRO] Falha ao compilar runtime modular.
    exit /b 1
)

:: 3. Portao Boot-0.5: Verificacao e Preparacao do Compilador Base
if not exist "build\intermediates" mkdir "build\intermediates"
if not exist "bin" mkdir "bin"
if not exist "lib" mkdir "lib"

:: Se bin\fluxc.exe nao existir mas stage1.ll existir, linka bin\fluxc.exe nativamente
if not exist "bin\fluxc.exe" (
    if exist "build\intermediates\stage1.ll" (
        echo [+] [Boot-0.5] Linkando bin\fluxc.exe a partir de stage1.ll...
        clang -O2 -Wno-deprecated-declarations -Wno-override-module -o bin\fluxc.exe build\intermediates\stage1.ll -Llib -lfluxrt -ladvapi32 -lws2_32 -lkernel32
        if errorlevel 1 goto fail
    ) else (
        echo [ERRO] bin\fluxc.exe ou build\intermediates\stage1.ll nao encontrados.
        exit /b 1
    )
)

:: 4. Portao Boot-1: Validacao de Autonomia do Compilador Nativo (bin/fluxc.exe)
echo [+] [Boot-1] Verificando autonomia e CLI de bin/fluxc.exe...
bin\fluxc.exe --version >nul 2>&1
if errorlevel 1 (
    echo [ERRO] bin\fluxc.exe falhou no teste --version
    exit /b 1
)
bin\fluxc.exe -v >nul 2>&1
if errorlevel 1 (
    echo [ERRO] bin\fluxc.exe falhou no teste -v
    exit /b 1
)
bin\fluxc.exe --explain E0001 >nul 2>&1
if errorlevel 1 (
    echo [ERRO] bin\fluxc.exe falhou no teste --explain E0001
    exit /b 1
)
echo [OK] Portao Boot-1 Aprovado: bin/fluxc.exe operacional e autonomo.

:: 5. Portao Boot-2: Fixpoint e Certificacao Deterministica (M5)
echo [+] [Boot-2] Limpando artefatos intermediarios anteriores (stage2.* / stage3.* / stage4.*)...
del /q /f build\intermediates\stage2.* build\intermediates\stage3.* build\intermediates\stage4.* 2>nul

echo [+] [Boot-2] Iniciando Certificacao de Fixpoint (Stage 1 -^> Stage 2 -^> Stage 3)...

:: Stage 1 -> Stage 2
echo [*] Compilando src/main.flux com bin/fluxc.exe (Stage 1) -^> build/intermediates/stage2...
bin\fluxc.exe --no-run --target llvm -o build\intermediates\stage2 src\main.flux
if errorlevel 1 (
    echo [ERRO] Falha ao compilar stage2 com bin/fluxc.exe.
    exit /b 1
)
if not exist "build\intermediates\stage2.ll" (
    echo [ERRO] build/intermediates/stage2.ll nao foi gerado.
    exit /b 1
)
if not exist "build\intermediates\stage2.exe" (
    echo [ERRO] build/intermediates/stage2.exe nao foi gerado.
    exit /b 1
)

:: Stage 2 -> Stage 3
echo [*] Compilando src/main.flux com stage2.exe (Stage 2) -^> build/intermediates/stage3...
build\intermediates\stage2.exe --no-run --target llvm -o build\intermediates\stage3 src\main.flux
if errorlevel 1 (
    echo [ERRO] Falha ao compilar stage3 com stage2.exe.
    exit /b 1
)
if not exist "build\intermediates\stage3.ll" (
    echo [ERRO] build/intermediates/stage3.ll nao foi gerado.
    exit /b 1
)
if not exist "build\intermediates\stage3.exe" (
    echo [ERRO] build/intermediates/stage3.exe nao foi gerado.
    exit /b 1
)

set "PROMOTE_EXE=build\intermediates\stage2.exe"
set "FIX_LL_A=build\intermediates\stage2.ll"
set "FIX_LL_B=build\intermediates\stage3.ll"

:: Verificacao de Fixpoint Deterministico: fc /b (com fallback Stage 3 -> Stage 4 quando LlvmBackend evolui)
echo [*] Comparando stage2.ll e stage3.ll bit a bit...
fc /b build\intermediates\stage2.ll build\intermediates\stage3.ll >nul 2>&1
if not errorlevel 1 goto fixpoint_ok

echo [!] stage2.ll ^(Stage 1 anterior^) difere de stage3.ll ^(evolucao no gerador LLVM IR^).
echo [*] Compilando src/main.flux com stage3.exe ^(Stage 3^) -^> build/intermediates/stage4 para validar fixpoint da nova geracao...
build\intermediates\stage3.exe --no-run --target llvm -o build\intermediates\stage4 src\main.flux
if errorlevel 1 (
    echo [ERRO] Falha ao compilar stage4 com stage3.exe.
    exit /b 1
)
if not exist "build\intermediates\stage4.ll" (
    echo [ERRO] build/intermediates/stage4.ll nao foi gerado.
    exit /b 1
)
echo [*] Comparando stage3.ll e stage4.ll bit a bit...
fc /b build\intermediates\stage3.ll build\intermediates\stage4.ll >nul 2>&1
if errorlevel 1 (
    echo [ERRO] DIVERGENCIA DETECTADA: stage3.ll e stage4.ll diferem em conteudo ^(nao-determinismo real^).
    exit /b 1
)
set "PROMOTE_EXE=build\intermediates\stage3.exe"
set "FIX_LL_A=build\intermediates\stage3.ll"
set "FIX_LL_B=build\intermediates\stage4.ll"

:fixpoint_ok
echo [*] Registrando hashes SHA-256...
certutil -hashfile "!FIX_LL_A!" SHA256 | findstr /v ":"
certutil -hashfile "!FIX_LL_B!" SHA256 | findstr /v ":"

echo ==============================================================================
echo [SUCESSO] FIXPOINT DETERMINISTICO ATINGIDO COM ZERO BYTES DE DIVERGENCIA!
echo          SHA-256^(!FIX_LL_A!^) == SHA-256^(!FIX_LL_B!^)
echo ==============================================================================

:: Promover compilador certificado para producao bin/fluxc.exe
echo [+] Promovendo !PROMOTE_EXE! para bin/fluxc.exe...
copy /y "!PROMOTE_EXE!" bin\fluxc.exe
if errorlevel 1 (
    echo [ERRO] Falha ao promover !PROMOTE_EXE! para bin/fluxc.exe. Verifique se o executavel esta em uso.
    goto fail
)

:: Snapshot Post-Build para Last-Good (--last-good)
if not exist "build\lkg\last-good" mkdir "build\lkg\last-good"
copy /y "bin\fluxc.exe" "build\lkg\last-good\fluxc.exe" >nul 2>&1

:: 5.5. Portao Boot-3: Auto-Teste Funcional Semantico Pos-Promocao
echo [+] [Boot-3] Executando Auto-Teste Funcional Semantico no bin/fluxc.exe promovido...
(
echo function ^(bootFat^) ^(as int64: n^) as int64 {
echo       route {
echo             n ^<= 1 ==^> { emit^(nice, 1, "base"^) }
echo             _ ==^> { emit^(nice, n * bootFat^(n - 1^), "rec"^) }
echo       }
echo }
echo function ^(bootDiv^) ^(as int64: a, as int64: b^) as int64 {
echo       mut as int64: q = ^(a /i b^) ? {
echo             ==^> emit^(fail, 0, "div_zero"^)
echo             ==^> emit^(nice, q, "div_ok"^)
echo       }
echo }
echo program ^(BootSelfTest^) {
echo       print^(bootFat^(5^)^)
echo       mut as int64: r0 = bootDiv^(21, 0^)
echo       print^(r0.sta + ":" + r0.msg^)
echo       mut as int64: r1 = bootDiv^(21, 3^)
echo       print^(r1.sta + ":" + r1.val^)
echo }
) > build\intermediates\boot3_selftest.flux

bin\fluxc.exe build\intermediates\boot3_selftest.flux > build\intermediates\boot3_out.txt 2>&1
if errorlevel 1 (
    echo [ERRO] Portao Boot-3 falhou na execucao de boot3_selftest.flux!
    type build\intermediates\boot3_out.txt
    del /q /f build\intermediates\boot3_selftest.flux build\intermediates\boot3_out.txt 2>nul
    goto fail
)
findstr /c:"120" build\intermediates\boot3_out.txt >nul 2>&1
if errorlevel 1 goto boot3_fail
findstr /c:"fail:div_zero" build\intermediates\boot3_out.txt >nul 2>&1
if errorlevel 1 goto boot3_fail
findstr /c:"nice:7" build\intermediates\boot3_out.txt >nul 2>&1
if errorlevel 1 goto boot3_fail

del /q /f build\intermediates\boot3_selftest.flux build\intermediates\boot3_out.txt 2>nul
echo [OK] Portao Boot-3 Aprovado: Recursao universal e Short Circuit verificados em Stage 2!

:: 6. Compilacao do FluxVM Self-Hosted (src\tools\fluxvm\fluxvm.flux)
echo [+] Compilando bin/fluxvm.exe Self-Hosted via bin/fluxc.exe...
del /q /f bin\fluxvm.exe bin\fluxvm.ll 2>nul
bin\fluxc.exe --no-run --target llvm -o bin\fluxvm src\tools\fluxvm\fluxvm.flux
if errorlevel 1 (
    echo [ERRO] Falha ao compilar bin/fluxvm.exe.
    exit /b 1
)
del /q /f bin\fluxvm.ll 2>nul
echo [OK] bin/fluxvm.exe Self-Hosted operacional.
if exist "bin\fluxvm.exe" copy /y "bin\fluxvm.exe" "build\lkg\last-good\fluxvm.exe" >nul 2>&1

:: 7. Compilacao de Ferramentas Nativas (src\tools\*)
echo [+] [Boot-4] Compilando Ferramentas Nativas (scripts\build_tools.bat)...
call scripts\build_tools.bat
if errorlevel 1 (
    echo [ERRO] Falha ao compilar ferramentas nativas.
    exit /b 1
)

:: 8. Compilacao de Drivers e Suites (scripts\build_drivers.bat)
echo [+] [Boot-5] Compilando Drivers e Suites (scripts\build_drivers.bat)...
call scripts\build_drivers.bat
if errorlevel 1 (
    echo [ERRO] Falha ao compilar drivers e suites.
    exit /b 1
)

echo ==============================================================================
echo [TheFlux] BOOTSTRAPPING CONCLUIDO COM EXITO 100%% NATIVO (MARCO M5)!
echo ==============================================================================
exit /b 0

:boot3_fail
echo [ERRO] Portao Boot-3 reprovado: saida semantica divergente do esperado!
type build\intermediates\boot3_out.txt
del /q /f build\intermediates\boot3_selftest.flux build\intermediates\boot3_out.txt 2>nul
goto fail

:fail
echo ==============================================================================
echo [ERRO] Falha durante o processo de bootstrapping.
echo ==============================================================================
exit /b 1
