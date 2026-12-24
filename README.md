<h1 align="center">RommFC</h1>

<p align="center">
  <strong>RomM Fullscreen/Controller</strong> — A Linux-only, controller-first fork of <a href="https://github.com/RompEmu/RomP">RomP</a> with bring-your-own emulators for every console <a href="https://romm.app">RomM</a> supports.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Linux%20only-blue" alt="Platform: Linux only">
  <a href="https://romm.app"><img src="https://img.shields.io/badge/RomM-5.0%2B-6f42c1" alt="Needs RomM 5.0 or newer"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-green" alt="License: GPL-3.0-or-later"></a>
</p>

---

## What is RommFC?

**RommFC** (*RomM Fullscreen/Controller*) turns your self-hosted [RomM](https://romm.app) library into a couch-ready Linux console launcher.

Upstream [RomP](https://github.com/RompEmu/RomP) already handles connecting to RomM, downloading ROMs, syncing saves, and running built-in sandboxed libretro cores. **RommFC** builds on top of it specifically for **Linux** to solve two big gaps:

1. **Play any console RomM supports with your own Linux emulators** — including **Nintendo Switch** (Eden, Ryujinx, Ryubing, Citron, Sudachi, etc.) and any other system that doesn't have a bundled libretro core, or swap any built-in core for your preferred standalone emulator.
2. **A true living-room Console Mode with full controller support** — launch fullscreen, navigate every screen with a gamepad, launch every game fullscreen automatically, and pull up the in-game menu overlay over **any** emulator (including Eden and Ryujinx) with the **Guide** button (`PS` / `Xbox` / `Home` or `Select + Start`).

> **Linux only:** RommFC is focused strictly on Linux (Wayland and X11). macOS and Windows builds are not supported or maintained in this fork.

---

## What's Different From RomP?

| Area | Upstream RomP | RommFC (This Fork) |
| --- | --- | --- |
| **Supported platforms** | macOS, Windows, Linux | **Linux only** |
| **Emulators** | Built-in libretro cores + xemu, RPCS3, PICO-8 | **All built-in cores + Bring Your Own Emulator for every RomM console** (70+ platforms including Switch, Xbox 360, PS4, etc.) |
| **Emulator formats** | Bundled cores only | Native Linux binaries, **AppImages**, commands on `PATH`, and **Flatpaks** (`flatpak run …`) |
| **Launcher modes** | Desktop window | **Desktop Mode** and fullscreen **Console Mode** (`--console` / `--desktop`, `F11`, or controller `Select`) |
| **Fullscreen games** | Optional preference | **Automatic fullscreen** for both built-in cores and custom emulators in Console Mode |
| **Controller UI** | Basic Library / Game navigation | **Full controller navigation** across Library, Game Page action buttons, all 6 Settings tabs, and high-contrast glowing cursor highlights |
| **In-Game Overlay** | Built-in libretro cores only | **Guide (`PS` / `Xbox` / `Home` or `Select + Start`) menu works over external emulators too** (floating always-on-top overlay over Eden, Ryujinx, PCSX2, etc., plus RommFC menus) |

---

## Key Features

### 1. Bring Your Own Emulators for Every RomM Console
- Open **Settings → Consoles** to see every console synced from your RomM server, or switch the filter to **All RomM consoles** to browse 70+ platforms with instant search.
- Pick a built-in core (when available) or select **Custom emulator** to point RommFC at any Linux binary, AppImage, shell script, or Flatpak command (`flatpak run <app-id>`).
- **Smart Linux auto-detection** automatically recognizes 30+ standalone emulators — including **Eden**, **Ryujinx**, **Ryubing**, **Citron**, **Sudachi**, **Torzu**, **Yuzu**, **Dolphin**, **PCSX2**, **RPCS3**, **Cemu**, **DuckStation**, **PPSSPP**, **Azahar / Citra**, **melonDS**, **Flycast**, **xemu**, **Vita3K**, **shadPS4**, **RetroArch**, **mGBA**, and more — and pre-fills launch arguments and fullscreen flags.
- Supports `{rom}`, `{rom_dir}`, and `{rom_name}` placeholders (appends the ROM path automatically if omitted) and warns inline if a picked file is missing executable permissions (`chmod +x`).
- Unconfigured consoles (like Nintendo Switch before setup) show a **Choose emulator…** button right on the game page that jumps straight to that console's settings card.

### 2. Desktop Mode & Fullscreen Console Mode
- Switch cleanly between **Desktop Mode** and **Console Mode** from **Settings → General**, the Library toolbar, **`F11`**, controller **`Select`**, or launch flags (`--console` / `--desktop`).
- **Console Mode** opens RommFC fullscreen, replaces the desktop sidebar with a streamlined console top bar, scales game shelves and cover art up for couch viewing, keeps controller button prompts visible, and remembers your Desktop window size/position when switching back.
- In Console Mode, **every game launches fullscreen automatically** (libretro cores, xemu, RPCS3, PICO-8, and custom external emulators via their configured fullscreen flag), and RommFC returns fullscreen when the emulator exits.

### 3. Guide Button Menu Overlay Over Every Game (Including External Emulators)
RomP's built-in **Guide** button (`PS` / `Xbox` / `Home`, or **`Select + Start`**, or your custom combo in **Settings → Players**) now works everywhere:

- **In built-in libretro cores:** opens RomP's full native in-game menu (Resume, Pause, Restart, Save states, Look, Volume, Controllers, Quit game).
- **Over external emulators (Eden, Ryujinx, Dolphin, PCSX2, etc.):** pops up a matching **always-on-top floating menu overlay** driven directly by your controller so you can **Resume**, **Quit game** cleanly, jump **Back to RommFC menu**, open **Settings / Console emulators**, toggle **Desktop / Console Mode**, or **Quit RommFC**.
- **In RommFC menus:** opens the same quick menu overlay (or press **`F10`** on keyboard).

### 4. Full Controller Navigation & High-Contrast Cursor
- **Library Grid:** Move across covers with D-pad/stick, switch consoles/lists with `L1`/`R1` (`LB`/`RB`), toggle Downloaded Only with `X`/`Square`, toggle Console Mode with `Select`, and spot your active game immediately via a high-contrast outer double-ring glow.
- **Game Page:** Move **Left / Right** across **Play / Download / Choose emulator…**, **Emulator…**, **Delete download**, and **Favorites** with a bright glowing highlight ring; **Up / Down** scrolls details; **`A` / `Cross`** activates the highlighted button; **`B` / `Circle`** goes back.
- **Settings:** Cycle all 6 tabs with `L1`/`R1`, move rows with `Up`/`Down`, adjust values with `Left`/`Right`, and confirm/pick emulators with `A`/`Cross`.

---

## Controller & Keyboard Shortcuts

| Action | PlayStation | Xbox | Keyboard |
| --- | --- | --- | --- |
| **Open / Close Game & Quick Menu** *(menus, cores & external emulators)* | `PS` *(or `Share + Options`)* | `Xbox / Guide` *(or `View + Menu`)* | `Esc` *(in core)* / `F10` |
| **Toggle Console / Desktop Mode** | `Share / Create` | `View / Select` | `F11` |
| **Navigate / Move Cursor** | `D-pad` / `Left Stick` | `D-pad` / `Left Stick` | `Arrow Keys` |
| **Confirm / Select** | `Cross` | `A` | `Enter` |
| **Back / Close Overlay** | `Circle` | `B` | `Esc` |
| **Previous / Next Console or Tab** | `L1` / `R1` | `LB` / `RB` | `[` / `]` |
| **Open Settings** *(from Library)* | `Options` | `Menu / Start` | `Ctrl+,` |
| **Configure Emulator** *(on Game Page)* | `Square` | `X` *(or `Y`)* | Click **Emulator…** |

---

## Setting Up a Custom Emulator (Example: Nintendo Switch)

1. Open **Settings → Consoles** (or open any Switch game and click **Choose emulator…**).
2. Search for **Switch** (if you haven't synced Switch games yet, switch the filter from **My library** to **All RomM consoles**).
3. Change **Emulator** to **Custom emulator**.
4. Click **Choose…** and pick your Linux emulator binary or `.AppImage` (for example `Eden.AppImage` or `Ryujinx`), or type a Flatpak command such as:
   ```text
   flatpak run io.github.ryubing.Ryujinx
   ```
5. RommFC auto-fills **Launch arguments** (e.g. `-g {rom}` for Eden/Citron/Sudachi or `{rom}` for Ryujinx) and **Fullscreen flag** (e.g. `-f` or `--fullscreen`).
6. Go back to your Switch game and press **Play**.

*(Note: Switch emulators like Eden and Ryujinx still require your own Switch `prod.keys` and firmware installed inside the emulator itself.)*

---

## Building & Running on Linux

### Requirements
- A [RomM](https://romm.app) server (version **5.0 or newer**)
- Rust (`stable` toolchain via [rustup](https://rustup.rs))
- C/C++ toolchain, CMake, and Linux audio/graphics/input development libraries

### 1. Install Build Dependencies

**Fedora:**
```bash
sudo dnf install -y \
  gcc gcc-c++ cmake make pkgconf-pkg-config \
  alsa-lib-devel mesa-libEGL-devel fontconfig-devel \
  pulseaudio-libs-devel systemd-devel wayland-devel \
  libxkbcommon-devel libxkbcommon-x11-devel
```

**Ubuntu / Debian:**
```bash
sudo apt-get update && sudo apt-get install -y \
  build-essential cmake pkg-config \
  libasound2-dev libegl-dev libfontconfig1-dev \
  libpulse-dev libudev-dev libwayland-dev \
  libxkbcommon-dev libxkbcommon-x11-0
```

**Arch Linux:**
```bash
sudo pacman -S --needed \
  base-devel cmake pkgconf \
  alsa-lib mesa fontconfig libpulse systemd-libs \
  wayland libxkbcommon libxkbcommon-x11
```

If you don't have Rust installed yet:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### 2. Build Both `romp` and `romp-runner`
Build the full workspace so `romp-runner` (used by built-in libretro cores) is placed right beside the main binary:

```bash
cargo build --release --locked
```

### 3. Launch RommFC
```bash
./target/release/romp            # Launch in your last saved mode
./target/release/romp --console  # Launch directly in fullscreen Console Mode
./target/release/romp --desktop  # Force Desktop Mode on launch
```

To run the full test suite (including headless UI render tests):
```bash
cargo test --workspace --locked
```

To package a Linux `.rpm`, `.deb`, or `.AppImage` locally into `dist/`:
```bash
make dist
```

*(Internal binary and data directory names remain `romp` / `~/.local/share/romp` so existing RomP libraries, downloads, and saves carry over seamlessly.)*

---

## Inherited From Upstream RomP

RommFC keeps all of upstream RomP's core RomM features intact:
- Automatic ROM downloading, offline play, and direct-from-library support
- Automatic BIOS fetching from RomM firmware
- Cloud save & save-state sync, save history, and multiple playthroughs (RomM 5.5+)
- Sandboxed built-in libretro cores with CRT / handheld shaders ("Looks")
- RetroAchievements popups and game-page checklists
- Multi-disc games, game versions, translation patches, and per-console controller remapping

---

## Credits & License

RommFC is a Linux-focused fork of [**RomP**](https://github.com/RompEmu/RomP) created by [Beshr Kayali Reinholdsson](https://beshr.com).

Licensed under the **GNU General Public License v3.0 or later** — see [LICENSE](LICENSE).
