@echo off
rem ======================================================================
rem  Pasta do larp (a que tem bin\larp.exe, options.ini e series-x.cmd):
set "LARP_DIR=D:\GTA6\GTA6.Xbox.v1.0.2.1\larp\Larp"
rem  larp.exe usado (vazio = %LARP_DIR%\bin\larp.exe). Pode apontar para
rem  o build do fork, ex.: D:\dev\GTA6\scarllet-larp-darne\target\release\larp.exe
set "LARP_EXE=D:\dev\GTA6\scarllet-larp-darne\target\release\larp.exe"
rem ======================================================================
rem
rem Preload dos pipelines (larp, branch juncao-pipelines): compila e grava
rem os blobs de tudo que as partidas anteriores listaram e fecha sozinho
rem antes do menu aceitar input. Ver docs\pipelines-100.md.
rem
rem Antes: ponha o larp.exe novo em %LARP_DIR%\bin\larp.exe (ou aponte
rem LARP_EXE acima para ele) e faca uma partida de captura com
rem jogar-larp.bat (entrar no mundo e andar) para preencher as listas.
rem
rem Chama o larp.exe DIRETO, com os mesmos argumentos e variaveis que
rem series-x.cmd -> bin\launch.ps1 montam. O launch.ps1 apaga toda LARP_*
rem antes de abrir o larp.exe, entao LARP_PRELOAD nao chegaria por ele.
rem
rem Argumentos: -SeriesS (como series-s.cmd), -Intro. Log:
rem %LARP_DIR%\logs\preload.log (o play.log da partida normal fica intacto).

setlocal EnableExtensions DisableDelayedExpansion
set "PKG=%LARP_DIR%"
set "EXE=%LARP_EXE%"
rem Como o launch.ps1: nenhuma LARP_* herdada do shell.
for /f "delims==" %%v in ('set LARP_ 2^>nul') do set "%%v="

call :prepare %*
if errorlevel 1 (
  pause
  exit /b 1
)

rem --- Preload ---
set "LARP_PRELOAD=1"
set "LARP_PRELOAD_THREADS=medium"
rem Tempo minimo antes de sair; o larp espera a fila de blobs esvaziar de
rem qualquer jeito.
set "LARP_PRELOAD_FLUSH_S=10"

echo Preload: o jogo abre, compila tudo no menu e fecha sozinho.
echo Depois jogue com jogar-larp.bat e procure "pipelines: after the hold" no play.log.
set "LOG=%PKG%\logs\preload.log"
call :run
set "CODE=%ERRORLEVEL%"
echo exit %CODE%
pause
exit /b %CODE%


rem ----------------------------------------------------------------------
rem O que o bin\launch.ps1 faz, em cmd.
:prepare
set "BIN=%PKG%\bin"
if not defined EXE set "EXE=%BIN%\larp.exe"
if not exist "%EXE%" (
  echo Nao achei "%EXE%". Ajuste LARP_DIR / LARP_EXE no topo deste arquivo.
  exit /b 1
)

rem Pasta do jogo: game-dir.txt (configure.cmd; UTF-8 com BOM, lido pelo
rem PowerShell), senao duas pastas acima do Larp (onde o jogo esta).
set "GAME_DIR="
if exist "%PKG%\game-dir.txt" for /f "usebackq delims=" %%g in (`powershell -NoProfile -Command "(Get-Content -LiteralPath '%PKG%\game-dir.txt' -TotalCount 1).Trim()"`) do set "GAME_DIR=%%g"
if not defined GAME_DIR for %%i in ("%PKG%\..\..") do set "GAME_DIR=%%~fi"
set "TITLE=%GAME_DIR%\game_scarlett_master.exe"
if not exist "%TITLE%" (
  echo Nao achei o jogo em "%TITLE%": rode configure.cmd na pasta do larp.
  exit /b 1
)

rem options.ini: frame_rate e stream_budget, como o launch.ps1.
set "FRAME_RATE=60"
set "STREAM_BUDGET=default"
if exist "%PKG%\options.ini" for /f "usebackq eol=; tokens=1,* delims==" %%a in ("%PKG%\options.ini") do call :option "%%a" "%%b"
if not "%FRAME_RATE%"=="30" if not "%FRAME_RATE%"=="40" if not "%FRAME_RATE%"=="60" (
  echo options.ini: frame_rate e 30, 40 ou 60, nao %FRAME_RATE%
  exit /b 1
)
set "BUDGET="
if /i "%STREAM_BUDGET%"=="default" goto budget_ok
set /a "N=%STREAM_BUDGET%" 2>nul
if not "%N%"=="%STREAM_BUDGET%" goto budget_bad
if %N% LSS 1 goto budget_bad
set "BUDGET=--stream-budget %STREAM_BUDGET%"
goto budget_ok
:budget_bad
echo options.ini: stream_budget e default ou um numero de MB, nao %STREAM_BUDGET%
exit /b 1
:budget_ok

rem Argumentos de series-x.cmd / series-s.cmd.
set "CONSOLE="
set "SKIP=-skipToIIS"
set "SERIES=X"
:args
if "%~1"=="" goto args_done
if /i "%~1"=="-SeriesS" (
  set "CONSOLE=--console series-s"
  set "SERIES=S"
)
if /i "%~1"=="-Intro" set "SKIP="
shift
goto args
:args_done

rem As variaveis do launch.ps1.
rem mesmas pastas do Launcher do Rafa (cache/saves das partidas do dono)
set "LARP_CACHE_DIR=%LOCALAPPDATA%\larp\cache"
set "LARP_DATA_DIR=%LOCALAPPDATA%\larp\data"
set "LARP_FRAME_RATE=%FRAME_RATE%"
set "LARP_DLSS_PATH=%BIN%\dlss"
set "LARP_FSR_PATH=%BIN%\fsr"
set "LARP_SHADER_REPLACE=%BIN%\shader-replace"
set "LARP_DS_TRIGGERS=1"
set "LARP_PROMPTS=auto"
set "LARP_CONTROLS_INI=D:\dev\GTA6\scarllet-larp-darne\tools\controls.ini"
set "LARP_TRAINER=1"
rem Opcionais do launch.ps1 (tire o rem para ligar):
rem set "LARP_MFG_UNLOCKER=1"
rem set "LARP_HDR=1"
exit /b 0

:option
set "K=%~1"
set "V=%~2"
if defined V for /f "tokens=1 delims=;#" %%c in ("%V%") do set "V=%%c"
if defined K set "K=%K: =%"
if defined V set "V=%V: =%"
if /i "%K%"=="frame_rate" set "FRAME_RATE=%V%"
if /i "%K%"=="stream_budget" set "STREAM_BUDGET=%V%"
exit /b 0

:run
if not exist "%LARP_CACHE_DIR%" mkdir "%LARP_CACHE_DIR%"
if not exist "%LARP_DATA_DIR%" mkdir "%LARP_DATA_DIR%"
if not exist "%PKG%\logs" mkdir "%PKG%\logs"
cd /d "%PKG%"
echo game: %TITLE%, as an Xbox Series %SERIES%
echo options.ini: %FRAME_RATE% frames a second, stream budget %STREAM_BUDGET%
echo larp: %EXE%
echo log:  %LOG%
"%EXE%" run "%TITLE%" --execute %CONSOLE% %BUDGET% -- %SKIP% > "%LOG%" 2> "%LOG%.err"
set "RC=%ERRORLEVEL%"
type "%LOG%.err" >> "%LOG%"
del "%LOG%.err"
exit /b %RC%
