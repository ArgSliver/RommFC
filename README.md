<div align="center">

<img src="crates/romp-app/assets/icon-macos.png" alt="RommFC icon" width="88" />

# RommFC

**RomM Fullscreen / Controller**
*A Linux-only, controller-first fork of [RomP](https://github.com/RompEmu/RomP) with bring-your-own emulators for every console [RomM](https://romm.app) supports.*

<p>
  <img src="https://img.shields.io/badge/Platform-Linux%20Only-1f6feb?style=flat-square&logo=linux&logoColor=white" alt="Platform: Linux Only" />
  <img src="https://img.shields.io/badge/Display-Wayland%20%26%20X11-0969da?style=flat-square" alt="Display: Wayland and X11" />
  <a href="https://romm.app"><img src="https://img.shields.io/badge/RomM-5.0%2B-6f42c1?style=flat-square" alt="Requires RomM 5.0+" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0--or--later-2da44e?style=flat-square" alt="License: GPL-3.0-or-later" /></a>
</p>

<p>
  <a href="#why-rommfc">Why RommFC</a> •
  <a href="#whats-different-from-romp">Comparison</a> •
  <a href="#controller--keyboard-shortcuts">Controls</a> •
  <a href="#setting-up-a-custom-emulator">Custom Emulators</a> •
  <a href="#building--running-on-linux">Build on Linux</a>
</p>

<br />

<img src="docs/screenshots/console-mode.png" alt="RommFC running in fullscreen Console Mode on Linux" width="100%" />

<sub><em>RommFC in fullscreen Console Mode on Linux — browsing Game Boy Advance, Wii U, and Nintendo Switch games with controller prompts and high-contrast cursor focus.</em></sub>

</div>

<br />

> [!NOTE]
> **Linux only:** RommFC is built and maintained strictly for Linux (Wayland & X11). macOS and Windows are not supported in this fork.

---

## Why RommFC?

**RommFC** (*RomM Fullscreen/Controller*) turns your self-hosted [RomM](https://romm.app) library into a couch-ready Linux console launcher.

Upstream [RomP](https://github.com/RompEmu/RomP) already excels at connecting to RomM, downloading ROMs, syncing saves, and running bundled libretro cores. **RommFC** extends it specifically for Linux living-room setups:

<table>
  <tr>
    <td width="50%" valign="top">
      <strong>🎮 Bring Your Own Emulators</strong><br />
      Play <em>any</em> of the 70+ consoles RomM supports — including <strong>Nintendo Switch</strong> (Eden, Ryujinx, Citron, Sudachi) and <strong>Wii U</strong> (Cemu) — using native Linux binaries, AppImages, or Flatpaks.
    </td>
    <td width="50%" valign="top">
      <strong>📺 Fullscreen Console Mode</strong><br />
      Switch between Desktop Mode and a fullscreen, couch-friendly Console Mode where every built-in core and custom emulator launches fullscreen automatically.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <strong>🕹️ Universal In-Game Guide Menu</strong><br />
      Press the <strong>Guide</strong> button (<kbd>PS</kbd> / <kbd>Xbox</kbd> / <kbd>Home</kbd>) over <em>any</em> running game — including external emulators like Eden — to pause it and open a controller-driven overlay.
    </td>
    <td width="50%" valign="top">
      <strong>✨ High-Contrast Controller UI</strong><br />
      Navigate your Library, Game Page action buttons, and all 6 Settings tabs entirely with a gamepad, backed by a bright glowing focus ring and live button prompts.
    </td>
  </tr>
</table>

---

## What's Different From RomP?

| Area | Upstream RomP | RommFC (This Fork) |
| :--- | :--- | :--- |
| **Target OS** | macOS, Windows, Linux | **Linux only** (Wayland & X11) |
| **Supported consoles** | Built-in libretro cores + xemu, RPCS3, PICO-8 | **All built-in cores + Bring Your Own Emulator for every RomM console** (70+ platforms) |
| **Emulator formats** | Bundled cores only | Native Linux binaries, **AppImages**, commands on `PATH`, and **Flatpaks** (`flatpak run …`) |
| **Launcher modes** | Desktop window | **Desktop Mode** & fullscreen **Console Mode** (`--console` / `--desktop`, <kbd>F11</kbd>, or <kbd>View</kbd>/<kbd>Select</kbd>) |
| **Fullscreen games** | Optional setting | **Automatic fullscreen** for both built-in cores and custom emulators in Console Mode |
| **Controller navigation** | Library & basic game controls | Full gamepad control across **Library**, **Game Page actions**, and **all 6 Settings tabs** with high-contrast cursor glow |
| **Guide button overlay** | Built-in libretro cores only | Works over **external emulators too** — pauses the emulator and pops up a matching controller overlay |

---

## Key Features

### 1. Bring Your Own Emulators for Every RomM Console
- Open **Settings → Consoles** to manage every platform in your RomM library, or switch the filter to **All RomM consoles** to search across 70+ systems.
- Keep a built-in core or switch any console to **Custom emulator** and point RommFC at an AppImage, native Linux binary, wrapper script, or Flatpak command (`flatpak run <app-id>`).
- **Smart auto-detection** recognizes 30+ popular Linux emulators and automatically pre-fills launch arguments and fullscreen flags.
- Supports `{rom}`, `{rom_dir}`, and `{rom_name}` placeholders (automatically appending the ROM path if omitted) and warns inline if a chosen file needs `chmod +x`.
- Consoles without an emulator yet display a **Choose emulator…** button right on the game page that jumps straight to that console's settings card.

<details>
<summary><strong>Supported auto-detected Linux emulators (30+)</strong></summary>

<br />

| Platform / Family | Auto-Detected Emulators |
| :--- | :--- |
| **Nintendo Switch** | Eden, Ryujinx, Ryubing, Citron, Sudachi, Torzu, Yuzu |
| **Nintendo (Home & Handheld)** | Cemu, Dolphin, Azahar, Citra, melonDS, mGBA, VisualBoyAdvance-M |
| **PlayStation** | RPCS3, PCSX2, DuckStation, PPSSPP, Vita3K, shadPS4 |
| **Xbox / Sega / Multi-System** | xemu, Xenia, Flycast, Redream, RetroArch, Mednafen, Ares |

*Any other Linux executable, AppImage, script, or Flatpak works too — just set its custom launch arguments and fullscreen flag.*

</details>

### 2. Desktop Mode & Fullscreen Console Mode
- Toggle instantly via **Settings → General**, the Library toolbar, <kbd>F11</kbd>, controller <kbd>View</kbd> / <kbd>Share</kbd>, or CLI flags (`--console` / `--desktop`).
- **Console Mode** launches fullscreen, swaps the desktop sidebar for a clean console top bar, scales cover art for living-room readability, keeps live gamepad prompts anchored at the bottom, and restores your previous desktop window size when switching back.
- Every game — built-in libretro core or external emulator — launches straight into fullscreen in Console Mode, and RommFC automatically returns fullscreen to the foreground when the emulator exits.

### 3. Guide Button Overlay Over Every Game
RomP's **Guide** button (<kbd>PS</kbd> / <kbd>Xbox</kbd> / <kbd>Home</kbd>, or <kbd>Select</kbd> + <kbd>Start</kbd>, or your custom combo in **Settings → Players**) now works consistently everywhere:

- **Inside built-in libretro cores:** opens RomP's native in-game menu (Resume, Pause, Restart, Save states, Look, Volume, Controllers, Quit game).
- **Over external emulators (Eden, Ryujinx, Cemu, Dolphin, PCSX2, etc.):** pauses the emulator process cleanly so controller inputs never bleed through, and pops up a matching controller-driven menu to **Resume**, **Quit game**, return **Back to RommFC**, open **Settings**, toggle **Desktop / Console Mode**, or **Quit RommFC**.
- **Inside RommFC menus:** opens the quick menu overlay directly (or press <kbd>F10</kbd> on keyboard).
- **Steam Big Picture / Gamescope friendly:** Remap **Home / Menu button** directly in **Settings → Players → Controller options** (pick presets like <kbd>LS</kbd>+<kbd>RS</kbd> / <kbd>L3</kbd>+<kbd>R3</kbd>, <kbd>View</kbd>+<kbd>Menu</kbd> without Guide, <kbd>LB</kbd>+<kbd>RB</kbd>, or click **Record…** for any custom 2–3 button combo) so RommFC never conflicts with Steam's Guide button.

### 4. High-Contrast Controller Navigation
- **Library:** Browse covers with D-pad / Left Stick, switch consoles with <kbd>LB</kbd> / <kbd>RB</kbd>, pick a random game with <kbd>X</kbd> / <kbd>Square</kbd>, toggle Console Mode with <kbd>View</kbd> / <kbd>Share</kbd>, and spot your selection immediately with a bright double-ring cursor glow.
- **Game Page:** Move <kbd>Left</kbd> / <kbd>Right</kbd> across **Play / Download / Choose emulator…**, **Emulator…**, **Delete download**, and **Favorites** with high-contrast action highlights; <kbd>Up</kbd> / <kbd>Down</kbd> scrolls game details.
- **Settings:** Cycle all 6 tabs with <kbd>LB</kbd> / <kbd>RB</kbd>, move rows with <kbd>Up</kbd> / <kbd>Down</kbd>, adjust values with <kbd>Left</kbd> / <kbd>Right</kbd>, and confirm with <kbd>A</kbd> / <kbd>Cross</kbd>.

---

## Controller & Keyboard Shortcuts

| Action | Xbox | PlayStation | Keyboard |
| :--- | :---: | :---: | :---: |
| **Open / Close Quick & In-Game Menu** *(everywhere)* | <kbd>Xbox</kbd> *(or <kbd>View</kbd>+<kbd>Menu</kbd>)* | <kbd>PS</kbd> *(or <kbd>Share</kbd>+<kbd>Options</kbd>)* | <kbd>Esc</kbd> *(in core)* / <kbd>F10</kbd> |
| **Toggle Console / Desktop Mode** | <kbd>View</kbd> | <kbd>Share</kbd> / <kbd>Create</kbd> | <kbd>F11</kbd> |
| **Move Cursor / Navigate** | <kbd>D-pad</kbd> / <kbd>Left Stick</kbd> | <kbd>D-pad</kbd> / <kbd>Left Stick</kbd> | <kbd>Arrow Keys</kbd> |
| **Open / Confirm** | <kbd>A</kbd> | <kbd>Cross</kbd> | <kbd>Enter</kbd> |
| **Back / Close Overlay** | <kbd>B</kbd> | <kbd>Circle</kbd> | <kbd>Esc</kbd> |
| **Previous / Next Console or Settings Tab** | <kbd>LB</kbd> / <kbd>RB</kbd> | <kbd>L1</kbd> / <kbd>R1</kbd> | <kbd>[</kbd> / <kbd>]</kbd> |
| **Surprise Me** *(from Library)* | <kbd>X</kbd> | <kbd>Square</kbd> | — |
| **Open Settings** *(from Library)* | <kbd>Menu</kbd> | <kbd>Options</kbd> | <kbd>Ctrl</kbd>+<kbd>,</kbd> |
| **Configure Emulator** *(on Game Page)* | <kbd>X</kbd> / <kbd>Y</kbd> | <kbd>Square</kbd> / <kbd>Triangle</kbd> | Click **Emulator…** |

---

## Setting Up a Custom Emulator

Using **Nintendo Switch** (Eden or Ryujinx) as an example:

1. Open **Settings → Consoles** (or open any Switch game and select **Choose emulator…**).
2. Search for **Switch** *(if none are synced yet, switch the filter from **My library** to **All RomM consoles**)*.
3. Change **Emulator** to **Custom emulator**.
4. Click **Choose…** and pick your Linux binary or `.AppImage` (e.g. `eden.appimage`), or enter a Flatpak command:
   ```text
   flatpak run io.github.ryubing.Ryujinx
   ```
5. RommFC automatically fills **Launch arguments** (such as `-g {rom}` for Eden or `{rom}` for Ryujinx) and **Fullscreen flag** (such as `-f` or `--fullscreen`).
6. Return to your game and press **Play**.

> [!TIP]
> Standalone emulators like Eden, Ryujinx, and Cemu still need their own firmware or decryption keys (such as Switch `prod.keys`) configured inside the emulator once before launching games through RommFC.

---

## Building & Running on Linux

### Prerequisites
- A running [RomM](https://romm.app) server (**v5.0+**)
- [Rust (`stable`)](https://rustup.rs) toolchain
- C/C++ compiler, CMake, and Linux audio / graphics / Wayland / X11 dev libraries

### 1. Install Build Dependencies

<details open>
<summary><strong>Fedora</strong></summary>

```bash
sudo dnf install -y \
  gcc gcc-c++ cmake make pkgconf-pkg-config \
  alsa-lib-devel mesa-libEGL-devel fontconfig-devel \
  pulseaudio-libs-devel systemd-devel wayland-devel \
  libxkbcommon-devel libxkbcommon-x11-devel
```

</details>

<details>
<summary><strong>Ubuntu / Debian</strong></summary>

```bash
sudo apt-get update && sudo apt-get install -y \
  build-essential cmake pkg-config \
  libasound2-dev libegl-dev libfontconfig1-dev \
  libpulse-dev libudev-dev libwayland-dev \
  libxkbcommon-dev libxkbcommon-x11-0
```

</details>

<details>
<summary><strong>Arch Linux</strong></summary>

```bash
sudo pacman -S --needed \
  base-devel cmake pkgconf \
  alsa-lib mesa fontconfig libpulse systemd-libs \
  wayland libxkbcommon libxkbcommon-x11
```

</details>

If Rust isn't installed yet:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### 2. Build Both `romp` and `romp-runner`
Build the full workspace so `romp-runner` (required for bundled libretro cores) sits right next to the launcher binary:

```bash
cargo build --release --locked
```

### 3. Launch RommFC

```bash
./target/release/romp            # Launch in your last saved mode
./target/release/romp --console  # Launch directly in fullscreen Console Mode
./target/release/romp --desktop  # Force Desktop Mode on launch
```

<details>
<summary><strong>Testing & Local Packaging (AppImage / RPM / DEB)</strong></summary>

```bash
# Run the full test suite (including headless UI render tests)
cargo test --workspace --locked

# Package Linux .AppImage, .rpm, .deb, and .tar.gz into dist/
make dist
```

</details>

> [!NOTE]
> Internal binary and data directory names remain `romp` / `~/.local/share/Romp` so existing RomP libraries, downloads, and saves carry over seamlessly.

---

## Inherited From Upstream RomP

RommFC preserves all of upstream RomP's core capabilities:

- Automatic ROM downloading, offline play, and direct-from-library launches
- Automatic BIOS fetching from RomM firmware
- Cloud save & save-state sync, save history, and multiple playthroughs (RomM 5.5+)
- Sandboxed built-in libretro cores with CRT & handheld shaders ("Looks")
- RetroAchievements notifications and game-page checklists
- Multi-disc games, game versions, translation patches, and per-console controller remapping

---

## Credits & License

RommFC is a Linux-only fork of [**RomP**](https://github.com/RompEmu/RomP) by [Beshr Kayali Reinholdsson](https://beshr.com).

Licensed under the **GNU General Public License v3.0 or later** — see [LICENSE](LICENSE).
