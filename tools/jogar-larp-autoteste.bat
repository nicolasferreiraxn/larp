@echo off
rem ======================================================================
rem  Pasta do larp (a que tem bin\larp.exe, options.ini e series-x.cmd):
set "LARP_DIR=D:\GTA6\GTA6.Xbox.v1.0.2.1\larp\Larp"
rem  larp.exe usado (vazio = %LARP_DIR%\bin\larp.exe): o build do autoteste
rem  (snapshot do indice em D:\dev\GTA6\snap-autoteste, CARGO_TARGET_DIR target-autoteste).
set "LARP_EXE=D:\dev\GTA6\scarllet-larp-darne\target-autoteste\release\larp.exe"
rem ======================================================================
rem
rem AUTOTESTE DAS TECLAS dentro do jogo (roteiro: docs\autoteste-teclas.md).
rem Igual ao jogar-larp-desempenho.bat (controles nativos, keymap, mouse,
rem menus...), com:
rem  - LARP_KEY_AUTOTEST=<grupo>: o larp aperta cada tecla da tabela cujo
rem    contexto esta ativo, uma por vez, pelo dispositivo de teclado nativo, e
rem    confere no registro das acoes se a acao certa disparou e so ela;
rem  - LARP_ACTION_PROBE=1 (as leituras do autoteste sao as da sonda) e
rem    LARP_CONTEXT_PROBE=1 (nomes dos contextos no log).
rem
rem Como usar: ponha o personagem no lugar do grupo, aperte F12 e nao toque
rem no teclado nem no mouse ate o log dizer "autotest: finished". F12 durante
rem o teste para (relatorio parcial). Se o log disser "autotest: PAUSED",
rem volte o personagem ao lugar e aperte F12 para continuar. Sem foco na
rem janela: crie o arquivo %LOCALAPPDATA%\larp\data\autoteste-iniciar.
rem
rem Argumentos: o grupo (onfoot, vehicle, map, menu, warning, all, agora, avisos; sem ele o
rem .bat pergunta), -Todas (LARP_KEY_AUTOTEST_ALL=1: testa tambem as teclas
rem de acoes perigosas, como atirar, detonar e largar a arma), -SeriesS,
rem -Intro.
rem Relatorio: %LOCALAPPDATA%\larp\data\autoteste-<grupo>-<data>.tsv; resumo:
rem   python D:\dev\GTA6\RE\ui\scripts\autoteste-relatorio.py
rem Log: %LARP_DIR%\logs\play-autoteste-<grupo>.log (refeito a cada partida).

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

rem --- Chaves novas (juncao-pipelines). Valores = padroes do larp. ---
rem Quantos pipelines usados ficam feitos desde o hold (0 = desliga a
rem retencao; a lista used-pipelines.txt e mantida).
set "LARP_KEEP_USED_MAX=8000"
rem 1 = o draw espera a variante quad ficar pronta (comportamento antigo).
set "LARP_QUAD_WAIT=0"
rem 0 = nao recusa nem poe ninguem em bad-pipelines.txt.
set "LARP_QUARANTINE=1"
rem DLSS preset K: o preset M (padrao) estraga superficies sob sol (issue #61 do larp)
set "LARP_DLSS_PRESET=K"

set "LOG=%PKG%\logs\play-autoteste-%LARP_KEY_AUTOTEST%.log"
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

rem Argumentos de series-x.cmd / series-s.cmd, mais os de medida.
set "CONSOLE="
set "SKIP=-skipToIIS"
set "SERIES=X"
set "FIRST_BINDING=1"
set "MEMCHECK_TTL=200"
set "GRUPO="
set "TODAS=0"
:args
if "%~1"=="" goto args_done
for %%g in (onfoot vehicle map menu warning all agora avisos) do if /i "%~1"=="%%g" set "GRUPO=%%g"
if /i "%~1"=="-Todas" set "TODAS=1"
if /i "%~1"=="-SeriesS" (
  set "CONSOLE=--console series-s"
  set "SERIES=S"
)
if /i "%~1"=="-Intro" set "SKIP="
if /i "%~1"=="-SemFirstBinding" set "FIRST_BINDING=0"
if /i "%~1"=="-SemCache" set "MEMCHECK_TTL=0"
shift
goto args
:args_done
if defined GRUPO goto grupo_ok
echo Grupos: onfoot (a pe num lugar aberto), vehicle (dentro de um carro parado),
echo         map (mapa aberto), menu (menu de pausa), warning (janela de confirmacao), all
echo         agora (os contextos ativos no F12, ex.: a loja), avisos (as teclas dos avisos dos ultimos 30 s)
set /p "GRUPO=Grupo do autoteste [onfoot]: "
if not defined GRUPO set "GRUPO=onfoot"
set "OK="
for %%g in (onfoot vehicle map menu warning all agora avisos) do if /i "%GRUPO%"=="%%g" set "OK=1"
if not defined OK (
  echo Grupo invalido: %GRUPO%
  exit /b 1
)
:grupo_ok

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
rem ==== pacote integrado: controles nativos, menu, Graficos, video, mapeamento, avisos, arte do teclado ====
set "LARP_NATIVE_KBM=1"
set "LARP_NATIVE_KBM_MOUSE=1"
set "LARP_NATIVE_KBM_AS_PAD=0"
set "LARP_NATIVE_KEYMAP=1"
set "LARP_LEGACY_PAD_KEYS=0"
set "LARP_NATIVE_MOUSE_LOOK=1"
set "LARP_MENU_CURSOR=1"
set "LARP_MENU_MAPPINGS=1"
set "LARP_GRAPHICS_MENU=1"
set "LARP_GRAPHICS_MENU_FIRST=1"
set "LARP_GRAPHICS_MENU_START=title"
set "LARP_GRAPHICS_MENU_TEXT=1"
set "LARP_KEYMAP_SCREEN=1"
set "LARP_KEYMAP_TAB=1"
set "LARP_KEYMAP_CELLS=1"
set "LARP_KEYMAP_SCREEN_REFRESH=rebuild"
set "LARP_PROMPT_ICONS=native"
set "LARP_PROMPT_DEVICE=auto"
set "LARP_PROMPT_KEYS_FALLBACK=virtual"
set "LARP_KEYBOARD_ART=auto"
set "LARP_LAST_INPUT=1"
set "LARP_KEYMAP_FILE=%LARP_DATA_DIR%\keymappings.xml"
rem ==== autoteste das teclas ====
set "LARP_KEY_AUTOTEST=%GRUPO%"
set "LARP_KEY_AUTOTEST_ALL=%TODAS%"
rem As leituras do autoteste sao as da sonda das acoes; nomes dos contextos:
set "LARP_ACTION_PROBE=1"
set "LARP_CONTEXT_PROBE=1"
rem ==== desempenho ====
rem Reordenacao dos bindings para os leitores de jogo (E, Tab segurado, tiro):
set "LARP_FIRST_BINDING_KEYS=%FIRST_BINDING%"
rem Validade (ms) das respostas do VirtualQuery guardadas (0 = sem cache):
set "LARP_MEMCHECK_TTL_MS=%MEMCHECK_TTL%"
rem aba Graficos nativa (primeira aba, textos reinseridos, ponte para o larp)
set "LARP_CONTROLS_INI=D:\dev\GTA6\scarllet-larp-darne\tools\controls.ini"
set "LARP_TRAINER=1"
rem Graficos: a placa nao e o gargalo (RTX 5090 ociosa; low e ultra deram os
rem mesmos ~8 fps). O settings.ini (F10) manda; para forcar DLSS qualidade:
rem set "LARP_UPSCALER=dlss"
rem set "LARP_UPSCALER_SCALE=0.667"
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
echo LARP_KEY_AUTOTEST=%LARP_KEY_AUTOTEST% LARP_KEY_AUTOTEST_ALL=%LARP_KEY_AUTOTEST_ALL%
echo No jogo: personagem no lugar do grupo, F12 para comecar, maos fora do teclado e do mouse.
echo Relatorio: %LARP_DATA_DIR%\autoteste-%LARP_KEY_AUTOTEST%-^<data^>.tsv
echo log:  %LOG%
"%EXE%" run "%TITLE%" --execute %CONSOLE% %BUDGET% -- %SKIP% > "%LOG%" 2> "%LOG%.err"
set "RC=%ERRORLEVEL%"
type "%LOG%.err" >> "%LOG%"
del "%LOG%.err"
exit /b %RC%
