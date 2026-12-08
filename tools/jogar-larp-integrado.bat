@echo off
rem ======================================================================
rem  Pasta do larp (a que tem bin\larp.exe, options.ini e series-x.cmd):
set "LARP_DIR=D:\GTA6\GTA6.Xbox.v1.0.2.1\larp\Larp"
rem  larp.exe usado (vazio = %LARP_DIR%\bin\larp.exe). Pode apontar para
rem  o build do fork, ex.: D:\dev\GTA6\scarllet-larp-darne\target\release\larp.exe
set "LARP_EXE=D:\dev\GTA6\scarllet-larp-darne\target-integrado\release\larp.exe"
rem ======================================================================
rem
rem Jogar normalmente (como series-x.cmd) com as chaves novas do branch
rem juncao-pipelines. Ver docs\pipelines-100.md.
rem
rem Chama o larp.exe DIRETO, com os mesmos argumentos e variaveis que
rem series-x.cmd -> bin\launch.ps1 montam. O launch.ps1 apaga toda LARP_*
rem antes de abrir o larp.exe, entao as chaves abaixo nao chegariam por ele.
rem
rem Argumentos: -SeriesS (como series-s.cmd), -Intro (mantem o video de
rem abertura). Log: %LARP_DIR%\logs\play-integrado.log (refeito a cada partida).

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
rem cursor nos menus: sonda (so log) + mouse real nas fontes MOUSE/CURSOR
rem sonda E1: loga o contexto de controle ativo
rem E3: liga o mouse as acoes INPUT_CURSOR_* e entrega o mouse ao mapeador
rem sonda: quais comportamentos de UI (hover/clique/foco) estao vivos
rem N1: sonda dos avisos (so log): acao INPUT_*, contexto, texto e icone de cada aviso
rem N2: liga o dispositivo teclado+mouse do proprio motor ao mapeador (ao lado do pad)
rem N2: mouse real pelo dispositivo (CURSOR_X/Y, MOUSE_X/Y, botoes, roda); 0 = desligado
rem N2: 1 = eventos do teclado levam o indice do pad (o titulo nao troca o dispositivo em uso)

set "LOG=%PKG%\logs\play-integrado.log"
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
set "LARP_KEYMAP_TAB=0"
set "LARP_KEYMAP_ROWS=1"
set "LARP_KEYMAP_CELLS=1"
set "LARP_KEYMAP_SCREEN_REFRESH=rebuild"
set "LARP_PROMPT_ICONS=native"
set "LARP_PROMPT_DEVICE=auto"
set "LARP_PROMPT_KEYS_FALLBACK=virtual"
set "LARP_PROMPT_PROBE=1"
set "LARP_KEYBOARD_ART=auto"
set "LARP_CONTEXT_PROBE=1"
set "LARP_LAST_INPUT=1"
set "LARP_ACTION_PROBE=1"
rem rastreador de UI (so log): F11 liga/desliga a gravacao; arquivo
rem %LARP_DATA_DIR%\ui-trace-AAAA-MM-DD.log (docs\rastreador-ui.md)
set "LARP_UI_TRACE=1"
set "LARP_KEYMAP_FILE=%LARP_DATA_DIR%\keymappings.xml"
rem aba Graficos nativa (primeira aba, textos reinseridos, ponte para o larp)
set "LARP_CONTROLS_INI=D:\dev\GTA6\scarllet-larp-darne\tools\controls.ini"
set "LARP_TRAINER=1"
rem Opcionais do launch.ps1 (tire o rem para ligar):
rem sonda so-log da linha nativa de teclas (etapa 1): 0x230eaa0 tipo->prefab e 0x18e4f70 registro de prefab
rem set "LARP_KEYMAP_ROW_PROBE=1"
rem linha nativa da pagina de teclas, passo a passo (0 = desligado, linhas atuais; 1..8 para no passo pedido;
rem qualquer falha loga "ERROR keymap row: step N ..." e volta sozinha as linhas atuais)
rem set "LARP_KEYMAP_ROW_STAGE=0"
rem nome da tecla ao lado do icone na celula (teste: o UIIcon desenha os nossos icones?)
rem set "LARP_KEYMAP_ROW_NAMES=1"
rem estagio 3 de teste: celula 1 <- Value, celula 2 <- Description (o que a linha ja serve)
rem set "LARP_KEYMAP_ROW_SOURCES=1"
rem estagio 2 com o prefab ORIGINAL da GeneralInfo do jogo (separa a busca do nosso carregamento)
rem set "LARP_KEYMAP_ROW_ORIGINAL=1"
rem pagina do botao numa aba nossa de layout largo (DEFAULT, como Jogabilidade); volta sozinha se nao ficar mais larga
rem set "LARP_KEYMAP_WIDE=1"
rem linhas de valor: as duas teclas no Value da linha (coluna direita da GeneralInfo); estagio 0 ou 1
rem set "LARP_KEYMAP_ROW_VALUE=1"
rem teste: icones ~INPUT_n~ no Value (se o RawText desenhar os icones)
rem set "LARP_KEYMAP_ROW_VALUE_ICONS=1"
rem estagio 2: as teclas na coluna direita da linha pela Description (texto rico com icones); o painel mostra as teclas
rem set "LARP_KEYMAP_ROW_DESC=1"
rem roda do mouse sobre painel (Registro): desvio do analogico por entalhe (padrao 8); focus = so o passo da lista
rem set "LARP_MENU_WHEEL_STICK=8"
rem set "LARP_MENU_WHEEL=focus"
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
