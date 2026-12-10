# LarpCity (`larp`)

[![CI](https://github.com/larpcity/larp/actions/workflows/ci.yml/badge.svg)](https://github.com/larpcity/larp/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/larpcity/larp?label=latest%20stable)](https://github.com/larpcity/larp/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)

> ## This branch: `jogo/v1.3.0`, native keyboard and mouse
>
> This is **nicolasferreiraxn's fork**, not an official LarpCity build. It is LarpCity **v1.3.0** (`f2d29fea`, the commit of the official v1.3.0 release) plus our work on **native keyboard and mouse** for build 1.0.2.1. Official builds come only from [larpcity/larp](https://github.com/larpcity/larp/releases). Report problems with this build in this fork's issues, not upstream. The pieces of this work are being upstreamed one PR at a time (#2144, #2146, #2148, #2149, #2172, #2844; #2147 is merged).
>
> ### Download and install
> The fork's [Releases](https://github.com/nicolasferreiraxn/larp/releases) have `larp-nossa-v1.3.0-N-windows-nvidia.zip`, built by GitHub Actions from this branch (`.github/workflows/release-nossa.yml`), with its SHA-256.
> 1. Install the **official** [LarpCity v1.3.0](https://github.com/larpcity/larp/releases/tag/v1.3.0) FULL package (`larp-v1.3.0-windows-FULL.zip`) and set it up as its README says (`configure.cmd`, `nv-profile`).
> 2. Keep the official `Larp\bin\larp.exe` (rename it `larp-official.exe`) so you can go back.
> 3. Extract our zip into the folder that **contains** `Larp` (you must not end up with `Larp\Larp`). It replaces `Larp\bin\larp.exe` and adds `LEIA-ME-nossa.txt`, `nossa.example.ini` and `LICENSE-nossa.txt`.
> 4. Start `series-x.cmd` / `series-s.cmd` as usual. **No `.bat` and no variables:** this build turns the native path on by itself.
>
> It uses the official package's `bin\shader-replace`, `dlss`, `fsr` and `D3D12` (no shader changed since v1.3.0). Your saves, `options.ini` and `controls.ini` are untouched.
>
> ### 144 fps
> `options.ini` (read by the official launcher) only takes 30, 40 or 60. Copy `nossa.example.ini` to `nossa.ini` in the same `Larp\` folder and uncomment `LARP_FRAME_RATE = 144` (any value from 61 to 1000; 1000 = no cap). Only with build 1.0.2.1 of the game: on any other build larp logs a warning and keeps 60. Your monitor's refresh rate and V-Sync still apply.
>
> ### What is native
> - **Keyboard and mouse go into the game's own control system**, the way RDR2 PC does it. There is no key-to-virtual-pad translation, and **upstream's keyboard/mouse-to-pad path is off** in this build. Prompts and the device the game shows follow real input, so they stay on PC while you use keyboard and mouse. A controller works as in upstream, and a controller left plugged in with a drifting stick no longer holds the mouse back. `F10 → Controls → Input mode: Gamepad` turns our path off.
> - **Mouse look**, and **flying with the mouse** from an aircraft's pilot seat.
> - **PC prompt icons**: on-screen prompts show the bound key or mouse button (one WASD icon for "move"); a keyboard and mouse picture replaces the pad art in Settings → Controls.
> - **Key mapping inside the game's own Settings** (a "Mouse and keyboard" page): two keys per action, conflicts marked, restore defaults. Saved in `Larp\keymappings.xml`.
> - **Mouse pointer in the game's menus.**
> - **Frame rate above 60** (see above).
>
> **Not on in this build:** the game's hidden Graphics tab in Settings, unhidden by our layer, is **off by default**. To try it, add `LARP_GRAPHICS_MENU = 1` to `Larp\nossa.ini`. Nothing above depends on it. Graphics settings stay in larp's `F10` menu, as in upstream.
>
> Docs: [`docs/controles-nativos.md`](docs/controles-nativos.md), [`docs/key-tables.md`](docs/key-tables.md), [`docs/mapeamento-teclado.md`](docs/mapeamento-teclado.md), [`docs/teclado-tela-controles.md`](docs/teclado-tela-controles.md), [`docs/cursor-menus.md`](docs/cursor-menus.md), and, for the optional Graphics tab, [`docs/graficos-menu.md`](docs/graficos-menu.md).
>
> ### Changing a default
> Every default is a `LARP_*` switch ([`docs/environment-variables.md`](docs/environment-variables.md)). The official launcher clears the shell's `LARP_*`, so put the line in `Larp\nossa.ini` (it wins over the launcher and the defaults). For example, `LARP_NATIVE_KBM = 0` goes back to upstream's keyboard path. If you run `larp.exe` directly, a variable you set yourself also wins over the defaults. Diagnostic probes and extra logs are off.
>
> ### Game files
> **This branch and its releases contain no game files.** The key-mapping page's row is built at run time from your own game's UI files: larp keeps the game's own row as the game loads it and changes two links, so nothing of the game is stored in the program. The page's names and descriptions in languages other than English and Portuguese are read from your game's own texts at run time. You need your own copy of the game, build 1.0.2.1. Every hook compares that build's code bytes first; on any other build it logs a warning and stays out.
>
> **On purpose, unlike upstream:** upstream input changes since v1.2.5-rc.1 (#3212, #3864, the flight claims in `mnk_pad`) are left out. This branch's input path is the one tested in game.
>
> ### Thanks
> **Tang** ([Tang000010](https://github.com/Tang000010) on GitHub, btb_100 on Discord) reviewed our key-mapping code and found real bugs in it (where a key comes from, the mapper state after an injection, applying with nothing changed, the prompt icons' key snapshot, Esc following the mapper, the HUD mouse icon, right-side modifier labels, keypad Enter, the pad-as-keyboard sensitivity), and gave us the input context tree that the Esc rule and the conflict check use. Thank you.
>
> Licensed under GPL-3.0-or-later, like upstream. Each release names the commit it was built from.
>
> ---
>
> ## Este branch: `jogo/v1.3.0`, teclado e mouse nativos (português)
>
> Este é o **fork de nicolasferreiraxn**, não é uma build oficial da LarpCity. É a LarpCity **v1.3.0** (`f2d29fea`, o commit da release oficial v1.3.0) mais o nosso trabalho de **teclado e mouse nativos** para a build 1.0.2.1. Builds oficiais só em [larpcity/larp](https://github.com/larpcity/larp/releases). Problemas com esta build vão nas issues deste fork, não no upstream. As partes deste trabalho estão indo para o upstream uma PR por vez (#2144, #2146, #2148, #2149, #2172, #2844; a #2147 já entrou).
>
> ### Baixar e instalar
> Os [Releases](https://github.com/nicolasferreiraxn/larp/releases) do fork têm `larp-nossa-v1.3.0-N-windows-nvidia.zip`, compilado pelo GitHub Actions a partir deste branch (`.github/workflows/release-nossa.yml`), com o SHA-256.
> 1. Instale o pacote FULL **oficial** da [LarpCity v1.3.0](https://github.com/larpcity/larp/releases/tag/v1.3.0) (`larp-v1.3.0-windows-FULL.zip`) e configure como o README dele manda (`configure.cmd`, `nv-profile`).
> 2. Guarde o `Larp\bin\larp.exe` oficial (renomeie para `larp-official.exe`) para poder voltar.
> 3. Extraia o nosso zip na pasta que **contém** a `Larp` (não pode ficar `Larp\Larp`). Ele troca o `Larp\bin\larp.exe` e acrescenta `LEIA-ME-nossa.txt`, `nossa.example.ini` e `LICENSE-nossa.txt`.
> 4. Abra `series-x.cmd` / `series-s.cmd` como sempre. **Sem `.bat` e sem variáveis:** esta build liga o caminho nativo sozinha.
>
> Usa o `bin\shader-replace`, `dlss`, `fsr` e `D3D12` do pacote oficial (nenhum shader mudou desde a v1.3.0). Saves, `options.ini` e `controls.ini` não são tocados.
>
> ### 144 fps
> O `options.ini` (lido pelo lançador oficial) só aceita 30, 40 ou 60. Copie `nossa.example.ini` para `nossa.ini` na mesma pasta `Larp\` e tire o `;` de `LARP_FRAME_RATE = 144` (qualquer valor de 61 a 1000; 1000 = sem limite). Só com a build 1.0.2.1 do jogo: em outra build o larp avisa no log e fica em 60. A taxa do monitor e o V-Sync continuam valendo.
>
> ### O que é nativo
> - **Teclado e mouse entram no sistema de controles do próprio jogo**, como no RDR2 de PC. Não há tradução de tecla para pad virtual, e **o caminho de teclado e mouse para pad do upstream fica desligado** nesta build. Os avisos na tela e o dispositivo que o jogo mostra seguem a entrada real, então ficam no PC enquanto você usa teclado e mouse. O controle funciona como no upstream, e um controle esquecido ligado com o analógico com drift não trava mais o mouse. `F10 → Controls → Input mode: Gamepad` desliga o nosso caminho.
> - **Câmera pelo mouse**, e **voo pelo mouse** no assento de piloto.
> - **Ícones de PC nos avisos**: os avisos mostram a tecla ou o botão do mouse (um ícone WASD para "mover"); um desenho de teclado e mouse substitui o do pad em Ajustes → Controles.
> - **Mapeamento de teclas dentro dos Ajustes do próprio jogo** (página "Mouse e teclado"): duas teclas por ação, conflitos marcados, restaurar padrão. Salvo em `Larp\keymappings.xml`.
> - **Ponteiro do mouse nos menus do jogo.**
> - **Mais de 60 quadros por segundo** (acima).
>
> **Não vem ligado nesta build:** a aba Gráficos escondida do jogo, que a nossa camada traz de volta nos Ajustes, fica **desligada por padrão**. Para experimentar, ponha `LARP_GRAPHICS_MENU = 1` no `Larp\nossa.ini`. Nada da lista acima depende dela. Os ajustes gráficos continuam no menu `F10` do larp, como no upstream.
>
> ### Trocar um padrão
> Cada padrão é uma chave `LARP_*` ([`docs/environment-variables.md`](docs/environment-variables.md)). O lançador oficial apaga as `LARP_*` do shell, então ponha a linha em `Larp\nossa.ini` (ela ganha do lançador e dos padrões). Por exemplo, `LARP_NATIVE_KBM = 0` volta ao teclado do upstream. Rodando o `larp.exe` direto, uma variável que você mesmo definir também ganha dos padrões. As sondas de diagnóstico e os logs extras ficam desligados.
>
> ### Arquivos do jogo
> **Este branch e os releases dele não têm arquivos do jogo.** A linha da página de teclas é montada em tempo de execução a partir dos arquivos de interface do seu próprio jogo: o larp guarda a linha do jogo quando o jogo a carrega e troca dois vínculos, então nada do jogo fica gravado no programa. Os nomes e as descrições da página nos idiomas que não são inglês e português são lidos dos textos do seu jogo em tempo de execução. É preciso ter a sua cópia do jogo, build 1.0.2.1. Cada hook compara antes os bytes de código dessa build; em outra build ele avisa no log e não entra.
>
> **De propósito, diferente do upstream:** as mudanças de entrada do upstream desde a v1.2.5-rc.1 (#3212, #3864, as reivindicações de voo no `mnk_pad`) ficaram de fora. O caminho de entrada deste branch é o testado no jogo.
>
> ### Agradecimentos
> **Tang** ([Tang000010](https://github.com/Tang000010) no GitHub, btb_100 no Discord) revisou o nosso código de mapeamento de teclas e achou bugs de verdade nele (de onde vem uma tecla, o estado do mapper depois de uma injeção, aplicar sem nada mudado, a foto das teclas dos ícones dos avisos, o Esc seguindo o mapper, o ícone do mouse no HUD, os nomes dos modificadores do lado direito, o Enter do teclado numérico, a sensibilidade do pad como teclado), e nos deu a árvore de contextos de entrada que a regra do Esc e a checagem de conflitos usam. Obrigado.
>
> Licença GPL-3.0-or-later, como o upstream. Cada release diz de qual commit foi compilada.
>
> The upstream README follows unchanged. / O README do upstream vem a seguir, sem mudanças.

**LarpCity** is a modified version of [VIctory](https://github.com/Marvisak/VIctory), a
compatibility layer that runs an Xbox Series title natively on Windows from
files the user supplies. LarpCity is its own project: it is not CNF's original `larp` ("CNF-Larp", the base it started from, see [Credits](#credits-contributors--license)) and not one of the other forks (`larp-amd`, `VIda-LARP`, `larp-amd-linux`, Darner, ...). A current LarpCity build shows `LarpCity vX.Y.Z` after the game's title in the window's title bar (LarpCity releases before v1.2.4 showed `larp NN fps` with no version; a build you compile yourself shows `LarpCity dev`) and writes a `LarpCity ... larp build vX.Y.Z` line to its log at start. The program and its files keep their names: `larp.exe`, the `Larp\` folder, `settings.ini` and every `LARP_*` variable.

**This repository contains no game files, code or assets.** You need your own
copy of the game. It is not affiliated with or endorsed by the game's
developer or publisher.

> **Questions, Saves & Setup Help:** Use **[GitHub Discussions (Q&A)](https://github.com/larpcity/larp/discussions)** or join **[Fluxer](https://fluxer.gg/AIsq2bg7)** (keep **GitHub Issues** for bug reports with `zip-logs`).
>
> **Want to Help Review or Contribute?** Read **[CONTRIBUTING.md](CONTRIBUTING.md)** and check the **[Maintainer & Triage Call (#909)](https://github.com/larpcity/larp/discussions/909)**.
>
> **Radicle P2P Mirror (backup if GitHub is unavailable):** **`rad:z2nvNqdyYH5xcH1zYiBKDdUS7C2cn`** — browse on **[app.radicle.xyz](https://app.radicle.xyz/nodes/iris.radicle.xyz/rad:z2nvNqdyYH5xcH1zYiBKDdUS7C2cn)** or clone directly via `rad clone rad:z2nvNqdyYH5xcH1zYiBKDdUS7C2cn` / `git clone https://iris.radicle.xyz/z2nvNqdyYH5xcH1zYiBKDdUS7C2cn.git`.

---

## Documentation Hub

| Guide | What It Covers |
|---|---|
| **[Releases — Which One Do I Download?](docs/releases.md)** | Stable vs AMD channels, FULL vs UPDATE zips, updating without recompiling shaders, verifying SHA-256 |
| **[Setup, Quick Start & Save Migration](docs/setup-and-quickstart.md)** | Required `Larp\` folder structure, `nv-profile`, VRAM presets (`series-s` vs `series-x`), laptop iGPU fix, save transfers, AmericasLauncher, [MFG Unlocker + Streamline](docs/setup-and-quickstart.md#6-mfg-unlocker-and-streamline-dlss-frame-generation) |
| **[Troubleshooting, Exit Codes & Crash Offsets](docs/troubleshooting-and-crashes.md)** | Instant fixes for `-2005270523`, `-1073741819` (AMD), `-1073740791` (`WaterTarget`), `-2147483645` (`+0x3e42541`, `+0x247af2d`, etc.) |
| **[Controls, Mouse & Keyboard, DualSense & Mods](docs/controls-and-input.md)** | Raw Input mouse capture, default PC action-game keys, custom [`controls.example.ini`](docs/controls.example.ini), native DualSense USB/BT, `mods\` loader |
| **[Community FAQ (Q&A)](docs/faq.md)** | Why RAM/FPS is better (UMA), Ray Tracing & resolution defaults, 5–10 min 8 GB crash fix, Profile Inspector `victory.exe` mistake, building from source |
| **[CLI & Environment Variables Reference](docs/environment-variables.md)** | Every `larp.exe` command and `LARP_*` environment switch |

---

## <a name="original-stock-source-vs-enhanced-fork"></a>Original Stock Source (CNF) vs. LarpCity

Both the **untouched original `larp` release (`1c2a608`)** and **LarpCity** (our enhanced build, the one this README describes) are preserved in this repository:

| Version | Branch / Release | Direct Source ZIP |
|---|---|---|
| **LarpCity (Recommended)** | [`main`](https://github.com/larpcity/larp/tree/main) / [**Latest Release**](https://github.com/larpcity/larp/releases/latest) | [Download LarpCity Source (.zip)](https://github.com/larpcity/larp/archive/refs/heads/main.zip) |
| **Original Stock `larp` by CNF (`1c2a608`)** | [`stock-original`](https://github.com/larpcity/larp/tree/stock-original) branch / `v1c2a608-stock-original` git tag (archive — not on the Releases page) | [Download Stock Source (.zip)](https://github.com/larpcity/larp/archive/refs/tags/v1c2a608-stock-original.zip) |

---

## 5-Step Quick Start

> **Easiest:** Download the **FULL** zip from [**Releases**](https://github.com/larpcity/larp/releases/latest) (e.g. `larp-v1.1.11-windows-nvidia-FULL.zip`, or `-linux-proton-FULL.zip`; AMD Radeon users use the latest **`-amd`** pre-release such as `v1.1.11-amd`) — it is the complete ready-to-run `Larp\` folder (`configure.cmd`, `series-s.cmd`, `series-x.cmd`, `bin\larp.exe`, `bin\dlss\`, `bin\fsr\`, `bin\D3D12\`, `bin\shader-replace\`). This is LarpCity's complete package: no CNF base package or files from another fork are needed. Extract it, run `configure.cmd` once (point it at your own game folder), then `series-x.cmd` / `series-s.cmd`. The smaller **UPDATE** zip (`~15.7 MB`) is only for people who already have a working `Larp\` folder (it replaces `bin\larp.exe` and keeps saves, settings, and shader cache intact).

1. **Extract the FULL release zip** (or, if updating, extract the UPDATE zip over your existing `Larp\` folder).
2. **Run `configure.cmd`** and select your unpacked game folder (containing `game_scarlett_master.exe` and `.rpf` files).
3. **NVIDIA GPUs — Set Shader Heap once.** In File Explorer, Shift-right-click the extracted folder containing `configure.cmd` and select **Copy as path**. Open **Windows PowerShell as Administrator**, type `cd -LiteralPath ` (including the space), paste the quoted folder path, and press Enter. From that folder run:
   ```powershell
   .\bin\larp.exe nv-profile --mb 2048
   ```
   Use `--mb 1024` for 8–10 GB VRAM cards. Run `.\bin\larp.exe nv-profile` from the same folder to check the setting.
4. **Laptops / CPUs with Integrated Graphics:** Go to **Windows Settings > System > Display > Graphics**, add `Larp\bin\larp.exe`, and set it to **High Performance** (your dedicated GPU).
5. **Launch via `series-s.cmd`** (recommended for 8–12 GB VRAM) or **`series-x.cmd`** (16 GB+ VRAM). **Wait for the shader compilation counter at the top of the window to reach 100%** — keyboard, mouse, and controller input are intentionally held until compilation finishes!

---

## Fast Self-Diagnosis (Most Common Issues)

*(Full details and register/offset tables in **[docs/troubleshooting-and-crashes.md](docs/troubleshooting-and-crashes.md)**.)*

| Symptom / Error | Cause & Fix |
|---|---|
| **`exit -2005270523`** (`0x887A0005` after loading screen) | **GPU Device Removed.** On NVIDIA, run `& "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 2048` (or `1024`) from **Admin PowerShell**. On 8–12 GB cards, use `series-s.cmd` and set `stream_budget = 2500` in `options.ini`. |
| **`exit -1073741819`** (`0xC0000005` on **AMD RX 9060 XT / 9070 / 9070 XT**) | If the fault is in **`amdxc64.dll`** during shader compilation, update to the newest **Windows AMD** package from the **AMD Radeon [Test]** pre-release and clear `Larp\cache` before relaunching. See [release channels](docs/releases.md#channels). |
| **`exit -1073740791`** (`WaterTarget: no host copy`) | **Wrong GPU or out of VRAM.** Force `Larp\bin\larp.exe` to **High Performance** in Windows Graphics Settings (fixes laptops/iGPUs), launch `series-s.cmd`, and set `stream_budget = 2000` in `options.ini`. |
| **`exit -2147483645`** (`+0x3e42541` in `crashes.log` after title screen) | **Missing texture DB file.** Verify `<game_dir>\data\ttdb\graphics\ttdb_graphics.ttpf` (`34,411,776` bytes) exists — incomplete game dumps sometimes omit the `graphics\` subfolder. |
| **`exit -2147483645`** (`+0x247af2d` at `System Init`, Frame 0) | **Custom output resolution assert.** **Fixed in [v4+](https://github.com/larpcity/larp/releases/latest)** (`2560x1440`, `1920x1080`, `1664x936`, `1280x720` now launch cleanly via legacy UI layout + 2 MiB-aligned UI pool sizing). On older builds, delete `resolution = ...` from `settings.ini`. |
| **`Error: no replacement shaders: none of these folders exists`** | You ran `larp.exe` outside the full Larp package. Place `larp.exe` inside **`Larp\bin\`** next to `shader-replace\`, `dlss\`, and `fsr\`, and launch via `series-s.cmd` / `series-x.cmd`. |
| **Keyboard / Mouse / Controller doesn't respond at startup** | Wait for the pipeline compilation bar at the top of the screen to finish! For DualSense/controllers, also **close Steam and DS4Windows** so they don't hijack the controller. |
| **Where is `controls.ini`? / How to transfer Darner saves?** | `controls.ini` is optional — copy [`docs/controls.example.ini`](docs/controls.example.ini) to `Larp\controls.ini` to customize keys. For saves, copy **both** `saves\` and `storage\` into `Larp\data\7952987A\` ([guide](docs/setup-and-quickstart.md#4-migrating-game-saves-darner--victory--foxhound--larp)). |
| **Missing voice audio on phone calls** | **Fixed in [`v2026.12.05-enhanced-v5`](https://github.com/larpcity/larp/releases/latest) and later releases** — ported `DECODE_CONVERT_OPUS` + `CONVERT_PCM` sample-rate conversion (`xapu.dll`) and XMA2 overlap carry/resume (`acphal.dll`). Update `Larp\bin\larp.exe` to the latest release. |

---

## Reporting Bugs (`larp zip-logs`)

If you hit an issue not covered above, generate a log archive. Before sharing, check file names and contents for personal information. The tool masks common Windows and Linux profile paths in text.

```powershell
& "C:\path\to\Larp\bin\larp.exe" zip-logs
```

Attach the generated `Larp\logs\larp-logs-*.zip` along with your GPU, driver version, CPU, RAM, and launcher (`series-s` / `series-x`) in **[GitHub Issues](https://github.com/larpcity/larp/issues)** or our **[Fluxer Community Channel](https://fluxer.gg/AIsq2bg7)**.

---

## What's Added in LarpCity (Up to v1.1.11 / v1.1.11-amd)

### Recent Release Highlights
- **v1.1.11 (Current Stable — Windows NVIDIA + Linux/Proton, Cache: NONE from `v1.1.7`–`v1.1.10`):**
  - **Hot Drawn-Pipeline Residency (`drawn-pipelines.txt`):** Records only the graphics pipelines actual draws use (zero hot-path lock contention, saved every 20 s and on exit) and keeps that hot subset resident from your 2nd launch onward — eliminating first-use driving hitches on 16–32 GB PCs without needing 64 GB RAM. Includes a built-in 4 GiB Windows commit-headroom OOM guard, `LARP_PRELOAD=1` skip, and `LARP_KEEP_DRAWN_PIPELINES=0` opt-out.
- **v1.1.11-amd (AMD Radeon [Pre-release Test]):**
  - Includes everything from `v1.1.9` + `v1.1.10` + `v1.1.11` (`#819` float null UAV, `drawn-pipelines.txt`, +12% FPS speedups, direct mouse camera, Series S 4K UI cap, auto TAA bypass with FSR, since reverted) **plus**:
  - **Pixel-shader `WaveReadLaneFirst` heap-index scalarization (#906, `LARP_HEAP_FIRST_LANE=1` on Windows AMD):** targets remaining `0x887A0006` low-VA view-heap page faults on RDNA 2/3/4 (`#151`, `#636`, `#430`) without touching compute shaders.
  - **AMD `amdxc64.dll` compiler-crash survival (#669, `LARP_COMPILER_GUARD=1`):** catches parallel compiler access violations (`#208`) on worker threads, records bad keys to `warm-bad.txt`, replaces the worker, and caps default AMD workers at 8.
  - **Opt-in AMD Radeon Anti-Lag 2 (#671, `F10 -> antilag2` or `LARP_ANTILAG2=1`)** and **Windows-only `LARP_NO_LIVE_QUADS` gate (#1039)** fixing `#1087` rainbow glass/glow on RDNA 4 under Linux/Proton.
- **v1.1.10 (Cache: NONE):**
  - **Direct 1:1 mouse camera ON by default** for KBM (`LARP_MOUSE_CAMERA=stick` or `0`/`off` to restore right-stick emulation).
  - **Series S 4K UI overlay swapchain cap (#1071)**, **Series X shorthand sub-4K presets & virtual-HUD UI pool fix (#1024)**, **automatic game TAA bypass with DLSS/FSR/DittoSR (#518, `LARP_KEEP_GAME_TAA=1` opt-out)** (since reverted: under DLSS/FSR/DittoSR the title runs its FidelityFX path instead of TAA2, so there is no second temporal pass to bypass; `taa` at `default` now keeps the title's own value and `LARP_KEEP_GAME_TAA` is gone), **Series S mode 7→6 TAA2 fallback & auto-detected `dlss\`/`fsr\` folders (#444)**, **built-in RTX 40/50 MFG Unlocker `2x`–`6x` (#640)**, **F10 Streamline/larp FG pacing switch (#503)**, **opt-in warmed graphics pipeline residency (#915, `LARP_KEEP_GRAPHICS_PIPELINES=1`, 64 GB+ RAM)**, **bounded parallel DXC builds (#531)**, and 14 maintainer-merged CPU/memory/stability fixes (`#768`, `#778`, `#805`, `#809`, `#911`, `#914`, `#934`, `#939`, `#940`, `#1095`, `#1096`, `#1106`, `#1111`, `#1127`).
- **v1.1.9 (Cache: NONE):**
  - **Measured RTX 3070 Ti A/B speedup:** **+12% median FPS** (`20.9 → 23.4`), **-20% p95** (`60.3 → 48.0 ms`), **-21% p99** (`66.6 → 52.7 ms`), **-41% longest spike** (`714.5 → 420.6 ms`) via once-per-submission buffer uploads, AVX2 shadow diffing, lock-free `RangeSet`, and DirectStorage scratch reuse (`#926`, `#899`, `#820`, `#811`, `#827`, `#868`, `#866`).
  - **RTX 5090 / Blackwell world-entry crash fix (#819)** (typed null UAVs match float channel formats), **8–12 GB VRAM pressure relief (#887, #641 `LARP_KEPT_MIPS_MB=512`)**, stale DLSS history reset (`#590`), and opt-in `LARP_REFLEX_SLEEP=0` (`#871`, `#770`).
- **v1.1.8 (Cache: NONE):**
  - Progressive host RAM leak fixed (`#795`, `#826`), 5-second periodic stutters removed (`#464`, `#497`), audio stutter/crackle fixed (`#515`, `#860` `LARP_AUDIO_LOCK=1`), hybrid-GPU laptop auto-selection (`#852`), DualSense R2 stuck-trigger fix (`#875`), 240Hz+ DSC borderless fix (`#804`), native `5120×1440` (`#508`), reversible F10 performance preset (`#824`), Linux/SteamOS/Proton `#755`/`#738`/`#720`/`#498`, and `v1.1.8-amd` live-quads breakthrough (`#353`/`#430`).
- **v1.1.7:** driver/adapter/PIX-scoped Windows PSO blobs (`#376`), NVIDIA 616.x 40–139 GB `ptxas` OOM leak fix (`#249`/`#452`), RAM-aware 9/12 pipeline workers (~8% faster cold compile) + blob-writer exit flush, configurable `LARP_PIPELINE_CACHE_DIR` / `pipeline_cache_dir` (`#512`), MFG Unlocker auto-Streamline backend (`#492`/`#438`/`#473`), per-minute `memory:` diagnostics (`#468`), Agility SDK loader (`#139`), crash stack-dump/watchdog switches (`#140`), full mouse button mapping, and optional Defender cache exclusion `.bat`.
- **v1.1.3 – v1.1.6:** `#335` BRDF/LUT drop fix, `#240` d16 integer view fix, `#227` dual-heap (1M + 2M) replacement shaders across all channels, `#153` vehicle auto-center & handbrake, `#296` live ultrawide HUD placement/scale, `#247` AMD loop register reduction, `#320`/`#301`/`#306` cross-page shader/readback/hot-path perf, `#309` `LARP_SKIP_INTRO`/`LARP_SKIP_BINK`, `#211` frame-82 audio lock fix, BC7 texture decode fix, native `3440×1440`, tabbed `F10` menu + live Controls editor, black ground tiles & save safety fixes.
- **v1.0.6 – v1.1.2:** FULL ready-to-run zips, FG UI/HUD exclusion, MVFG any-GPU frame gen, Streamline FG, DittoSR, direct 1:1 mouse camera & world-map mouse, first-person view (`F7`), wave64 stall-guard retry, Wine/Proton fixes, phone-call Opus/XMA2 audio fix, custom resolutions (`1440p`/`1080p`/`936p`/`720p`), water mosaic fix, aspect-ratio pillarbox, and 9-language UI localisation.

### Core Built-in Features
- **11-Language UI Localisation (`--lang` / `LARP_LANGUAGE` / `F10` Language Menu):** English, Deutsch, Français, Español, Italiano, Polski, Português (Brasil), Русский, Türkçe, 简体中文, and 繁體中文.
- **Full Mouse & Keyboard + Live `F10 → Controls` Editor (`LARP_CONTROLS=auto|mnk|pad`):** Raw Input mouse look, direct 1:1 camera, world-map mouse, full mouse-button bindings, keyboard driving toggle, and custom `controls.ini`.
- **Native DualSense / DualSense Edge / DualShock 4 HID** (USB & Bluetooth) with rumble, lightbar (`LARP_DS_LIGHTBAR`), adaptive triggers (`LARP_DS_TRIGGERS=1`), and PlayStation / PC keycap prompts (`LARP_PROMPTS=auto|playstation|keys|xbox`).
- **Upscalers & Frame Gen:** DLSS, FSR, DittoSR, MVFG, NVIDIA Streamline FG (`LARP_FG_BACKEND=streamline`, or picked automatically when `LARP_MFG_UNLOCKER=1` and the Streamline files are present), Reflex, HDR10 (`LARP_HDR=1`), live Exposure slider, and `LARP_MFG_UNLOCKER=1`. The multiplier is chosen in the MFG Unlocker menu (Backspace by default), not only in `F10`. Setup: [docs/setup-and-quickstart.md](docs/setup-and-quickstart.md#6-mfg-unlocker-and-streamline-dlss-frame-generation).
- **Built-in Tools:** `larp nv-profile` (auto NVIDIA shader heap without Profile Inspector), `larp zip-logs` (sanitized log packager), startup hardware/driver advisor, `mods\` DLL/ASI loader, and `LARP_TRAINER=1`.

---

## Building from Source

Requirements: Windows 10/11 x64, Rust (`stable`), Visual Studio 2022 C++ Build Tools, and Windows 10/11 SDK (`dxc.exe`).

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable'
cargo test --workspace
cargo build --release -p larp
# Then copy target\release\larp.exe into your Larp\bin\ folder!
```

### Running a source build in place

`cargo build --release -p larp` makes `target\release\larp.exe` and compiles the replacement shaders into `target\shader-replace\`, which `target\release\larp.exe` finds on its own. The other runtime files are redistributable SDK files that are not in this repository; they come with the **FULL** release package. Copying `larp.exe` into a FULL package's `Larp\bin\` (above) gives it all of them. To run `target\release\larp.exe` where it was built, give it each piece:

| Runtime piece | Where `larp.exe` looks | For `target\release\larp.exe` |
|---|---|---|
| Replacement shaders | `LARP_SHADER_REPLACE`, else `shader-replace\` beside `larp.exe`, else the build tree's `target\shader-replace` | Nothing to do: `target\release\larp.exe` finds `target\shader-replace` on its own (#1897). With a custom `CARGO_TARGET_DIR`, set `LARP_SHADER_REPLACE` to that folder's `shader-replace`. Do not point it at `shaders\replace\`: those are the HLSL sources, and every file there is refused. |
| Agility SDK (D3D12 runtime) | `D3D12\D3D12Core.dll` beside `larp.exe` | Copy the package's `bin\D3D12\` folder to `target\release\D3D12\`, or take `D3D12Core.dll` and `d3d12SDKLayers.dll` from `build\native\bin\x64\` of the NuGet package [`Microsoft.Direct3D.D3D12` 1.620.2](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2) (the version `apps/larp/src/agility.rs` asks for). Without it, larp runs on Windows' own D3D12 runtime, logs `D3D12 runtime: asking Windows for SDK version ... (no D3D12\D3D12Core.dll beside larp.exe)`, and byte-offset buffer views are off. |
| DLSS | `LARP_DLSS_PATH`, else `dlss\` beside `larp.exe` | Copy the package's `bin\dlss\` to `target\release\dlss\`, or set `LARP_DLSS_PATH` to it. |
| FSR | `LARP_FSR_PATH`, else `fsr\` beside `larp.exe` | Copy the package's `bin\fsr\` to `target\release\fsr\`, or set `LARP_FSR_PATH` to it. With neither, FSR is unavailable. |
| SDL3 (pads, optional) | `LARP_SDL_PATH`'s folder, else `SDL3.dll` beside `larp.exe` | Not in the release package. If you want it (Switch Pro, 8BitDo and generic pads), take `SDL3.dll` from an official SDL 3.4.x or newer Windows x64 release, as in [controls-and-input.md §3](docs/controls-and-input.md#3-other-controllers-via-sdl3-switch-pro-8bitdo-generic-bluetoothusb-pads). Put it in `target\release\`, or set `LARP_SDL_PATH` to its folder. A DualSense read through SDL gets no adaptive triggers or light bar effects. Without it, larp's own backend reads XInput pads and DualSense / DualShock 4 pads over HID. By default it reads the PlayStation pads only while no XInput pad is connected. `LARP_DUALSENSE=1` reads both kinds, and `LARP_DUALSENSE=0` reads no PlayStation pad. |

`larp.exe` links the Visual C++ runtime dynamically (it imports `MSVCP140.dll` and `VCRUNTIME140.dll`). Copied to a PC without the [Visual C++ 2015-2022 x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe), it will not start, so install that there first.

With no DLSS or FSR folder, nothing answers the title's upscaler and its own path runs; on NVIDIA with `series-s` that path can leave the 3D scene black (#81). Give larp the `dlss\` folder (or `LARP_UPSCALER=dlss` with `LARP_DLSS_PATH`) before reporting a black picture from a source build.

A launch from the repository root, in PowerShell:

```powershell
$env:LARP_DLSS_PATH = 'C:\path\to\dlss'      # folder with nvngx_dlss.dll
$env:LARP_UPSCALER  = 'dlss'
& .\target\release\larp.exe run "C:\path\to\game_scarlett_master.exe" --execute --console series-s
```

See **[CONTRIBUTING.md](CONTRIBUTING.md)** for PR rules, CI checks, and how to join our triage/reviewer team.

---

## Credits, Contributors & License

### Upstream Foundations
- **CNF (`larp` commit `1c2a608`, `GPL-3.0-or-later`)** — original `larp` base preserved untouched on the [`stock-original`](https://github.com/larpcity/larp/tree/stock-original) branch.
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors (`GPL-3.0-or-later`).
- **[Darner](https://github.com/tyr0nsur/Darner)** and contributors (`GPL-3.0-or-later`) for DualSense HID, button prompts, `nv-profile`, HDR10, exposure, AMD `amdxc64` fixes, phone audio, direct mouse camera, and Z-ROX controller hold.
- **[XCL](https://github.com/ivall/xcl)** by ivall and contributors (`GPL-2.0-only`) as behavioral reference.

### Community Contributors & Maintainers
Huge thanks to everyone whose PRs, debugging, DRED/RGD captures, and hardware testing made LarpCity possible:
- **Core Reviewers, GPU, Shaders, Memory & Stability:** `@vanya890`, `@ZerefDragnee1l`, `@Kal0s-design`, `@weidana678-star`, `@snakeed`, `@erdtreefaithful`, `@yyc160`, `@kadiratesdev`, `@ambrosia-works`, `@Lakanya`, `@smacket-dev`, `@prikhi`, `@SteamEngineAmur`, `@ExzoTikStyle`, `@unluckiestly`, `@mikakod`, `@az1111mb`, `@HolyRoses`, `@DriifterSelf`, `@Logan1h`, `@iws322112`, `@rtho782`, `@kirksw`, `@talfour`, `@Sans0001010`, `@owsware`, `@Bud-Open`, **Mitto** (`drawn-pipelines.txt` hot-PSO residency design).
- **AMD RDNA Debugging, Live-Quads Breakthrough & Community Forks:** `@Dyll-Dot`, `@Skilletz-ttv`, `@Spo7ty`, `@iceboerg00` (`larp-amd`), `@Bov3rs` (`larp-amd`), `@Zelbrad` (`VIda-LARP`), `@StormicK` (`larp-amd-linux`), `@MrStuffnStuff` ([`MrStuffnStuff/larp-amd-linux`](https://github.com/MrStuffnStuff/larp-amd-linux)).
- **Linux / SteamOS / Proton:** `@cadae`, `@r32601366`.
- **Controls, Input, Ultrawide, UI & Localisation:** `@greedtv92`, `@IndianStalker`, `@Kassadd`, `@860776819`, `@Logard0`, `@Lynat1k`, `@Wraithstalker90`, `@H-Bole`, `@Magn-coder`, `@SheppardX`, `@Omnicrash`, `@compl3xity1337`.
- **Fluxer Community Moderators:** **Xinsys** (`Xinsys#6772`) and **NotPecunia** (`9soqko#7988`).

Licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE).

