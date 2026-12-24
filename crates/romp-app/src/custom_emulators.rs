//! User-supplied external emulators, configurable per RomM platform slug.
//!
//! Allows playing consoles RomP doesn't bundle a built-in emulator for (such as
//! Nintendo Switch via Ryujinx, Eden, Citron, Sudachi, etc.) or replacing any
//! built-in core with a standalone emulator installed on Linux.

use crate::external::Running;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub const STORE_KEY: &str = "custom_emulators";

/// A user-configured standalone emulator for a single RomM platform slug.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomEmulator {
    /// Whether this custom emulator is selected as the active emulator for the console.
    pub enabled: bool,
    /// Display name shown in Settings and status messages (e.g. "Ryujinx", "Eden").
    pub name: String,
    /// Path to the executable / AppImage / script, or a command (e.g. "flatpak run org.ryujinx.Ryujinx").
    pub program: String,
    /// Optional launch arguments template. Supports `{rom}`, `{rom_dir}`, and `{rom_name}`.
    /// When empty or missing `{rom}`, the ROM path is appended automatically.
    pub args: String,
    /// Extra arguments inserted when launching in fullscreen or Console Mode (e.g. `--fullscreen` or `-f`).
    pub fullscreen_args: String,
}

impl CustomEmulator {
    /// Creates a configuration from a program path/command, pre-filling known emulator defaults.
    pub fn from_program(program: &str) -> Self {
        let trimmed = program.trim();
        if let Some(preset) = detect_preset(trimmed) {
            Self {
                enabled: true,
                name: preset.name.to_string(),
                program: trimmed.to_string(),
                args: preset.args.to_string(),
                fullscreen_args: preset.fullscreen_args.to_string(),
            }
        } else {
            Self {
                enabled: true,
                name: derive_name(trimmed),
                program: trimmed.to_string(),
                args: "{rom}".to_string(),
                fullscreen_args: String::new(),
            }
        }
    }

    pub fn display_name(&self) -> String {
        if !self.name.trim().is_empty() {
            return self.name.trim().to_string();
        }
        let derived = derive_name(&self.program);
        if derived.is_empty() {
            "Custom emulator".to_string()
        } else {
            derived
        }
    }

    /// Whether a program string has been configured (even if currently missing on disk).
    pub fn has_program(&self) -> bool {
        !self.program.trim().is_empty()
    }

    /// Whether the configured program exists and can be executed on this computer.
    pub fn is_usable(&self) -> bool {
        matches!(validate_program(&self.program), ProgramStatus::Ready(_))
    }

    /// Whether this custom emulator should be used when launching a game for its platform.
    pub fn is_active(&self) -> bool {
        self.enabled && self.is_usable()
    }
}

pub type CustomEmulators = BTreeMap<String, CustomEmulator>;

pub fn from_json(text: Option<&str>) -> CustomEmulators {
    text.and_then(|t| serde_json::from_str(t).ok())
        .unwrap_or_default()
}

pub fn to_json(map: &CustomEmulators) -> String {
    serde_json::to_string(map).expect("custom emulators serialize")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmulatorPreset {
    pub name: &'static str,
    pub args: &'static str,
    pub fullscreen_args: &'static str,
}

/// Known standalone Linux emulators and their standard CLI flags.
/// Matched case-insensitively against the executable name or Flatpak app ID.
const PRESETS: &[(&[&str], EmulatorPreset)] = &[
    (
        &["ryubing"],
        EmulatorPreset {
            name: "Ryubing",
            args: "{rom}",
            fullscreen_args: "--fullscreen",
        },
    ),
    (
        &["ryujinx"],
        EmulatorPreset {
            name: "Ryujinx",
            args: "{rom}",
            fullscreen_args: "--fullscreen",
        },
    ),
    (
        &["eden"],
        EmulatorPreset {
            name: "Eden",
            args: "-g {rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["citron"],
        EmulatorPreset {
            name: "Citron",
            args: "-g {rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["sudachi"],
        EmulatorPreset {
            name: "Sudachi",
            args: "-g {rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["torzu"],
        EmulatorPreset {
            name: "Torzu",
            args: "-g {rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["suyu"],
        EmulatorPreset {
            name: "Suyu",
            args: "-g {rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["yuzu"],
        EmulatorPreset {
            name: "Yuzu",
            args: "-g {rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["dolphin-emu", "dolphin"],
        EmulatorPreset {
            name: "Dolphin",
            args: "-b -e {rom}",
            fullscreen_args: "-C Dolphin.Display.Fullscreen=True",
        },
    ),
    (
        &["pcsx2"],
        EmulatorPreset {
            name: "PCSX2",
            args: "-batch -- {rom}",
            fullscreen_args: "-fullscreen",
        },
    ),
    (
        &["rpcs3"],
        EmulatorPreset {
            name: "RPCS3",
            args: "--no-gui {rom}",
            fullscreen_args: "--fullscreen",
        },
    ),
    (
        &["cemu"],
        EmulatorPreset {
            name: "Cemu",
            args: "-g {rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["duckstation"],
        EmulatorPreset {
            name: "DuckStation",
            args: "-batch -- {rom}",
            fullscreen_args: "-fullscreen",
        },
    ),
    (
        &["ppsspp"],
        EmulatorPreset {
            name: "PPSSPP",
            args: "{rom}",
            fullscreen_args: "--fullscreen",
        },
    ),
    (
        &["azahar"],
        EmulatorPreset {
            name: "Azahar",
            args: "{rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["lime3ds"],
        EmulatorPreset {
            name: "Lime3DS",
            args: "{rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["citra"],
        EmulatorPreset {
            name: "Citra",
            args: "{rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["melonds"],
        EmulatorPreset {
            name: "melonDS",
            args: "{rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["flycast"],
        EmulatorPreset {
            name: "Flycast",
            args: "{rom}",
            fullscreen_args: "-config window:fullscreen=yes",
        },
    ),
    (
        &["xemu"],
        EmulatorPreset {
            name: "xemu",
            args: "-dvd_path {rom}",
            fullscreen_args: "-full-screen",
        },
    ),
    (
        &["xenia"],
        EmulatorPreset {
            name: "Xenia",
            args: "{rom}",
            fullscreen_args: "--fullscreen",
        },
    ),
    (
        &["vita3k"],
        EmulatorPreset {
            name: "Vita3K",
            args: "{rom}",
            fullscreen_args: "--fullscreen",
        },
    ),
    (
        &["shadps4"],
        EmulatorPreset {
            name: "shadPS4",
            args: "{rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["retroarch"],
        EmulatorPreset {
            name: "RetroArch",
            args: "{rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["mgba"],
        EmulatorPreset {
            name: "mGBA",
            args: "{rom}",
            fullscreen_args: "-f",
        },
    ),
    (
        &["snes9x"],
        EmulatorPreset {
            name: "Snes9x",
            args: "{rom}",
            fullscreen_args: "-fullscreen",
        },
    ),
    (
        &["mednafen"],
        EmulatorPreset {
            name: "Mednafen",
            args: "{rom}",
            fullscreen_args: "-video.fs 1",
        },
    ),
    (
        &["ares"],
        EmulatorPreset {
            name: "ares",
            args: "{rom}",
            fullscreen_args: "--fullscreen",
        },
    ),
    (
        &["scummvm"],
        EmulatorPreset {
            name: "ScummVM",
            args: "{rom}",
            fullscreen_args: "--fullscreen",
        },
    ),
    (
        &["bigpemu"],
        EmulatorPreset {
            name: "BigPEmu",
            args: "{rom}",
            fullscreen_args: "",
        },
    ),
    (
        &["pico8"],
        EmulatorPreset {
            name: "PICO-8",
            args: "-run {rom}",
            fullscreen_args: "-windowed 0",
        },
    ),
];

/// Identifies a known emulator preset from a binary path, AppImage name, or Flatpak command.
pub fn detect_preset(program: &str) -> Option<EmulatorPreset> {
    let target = preset_match_target(program).to_ascii_lowercase();
    if target.is_empty() {
        return None;
    }
    PRESETS
        .iter()
        .find(|(needles, _)| needles.iter().any(|needle| target.contains(needle)))
        .map(|(_, preset)| *preset)
}

fn preset_match_target(program: &str) -> String {
    let trimmed = program.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    // If it's a direct path (possibly containing spaces), inspect its file name.
    if Path::new(trimmed).is_file() {
        return Path::new(trimmed)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
    }
    let tokens = split_args(trimmed);
    if tokens.first().is_some_and(|t| t == "flatpak") {
        // e.g. `flatpak run org.ryujinx.Ryujinx` -> inspect the app ID token.
        if let Some(app_id) = tokens
            .iter()
            .skip(1)
            .find(|t| !t.starts_with('-') && *t != "run")
        {
            return app_id.clone();
        }
    }
    tokens
        .first()
        .and_then(|t| Path::new(t).file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Derives a clean human-readable name from an executable path or command.
pub fn derive_name(program: &str) -> String {
    let target = preset_match_target(program);
    if target.is_empty() {
        return String::new();
    }
    // For Flatpak IDs like `org.ryujinx.Ryujinx`, use the trailing segment.
    let base = if target.matches('.').count() >= 2
        && !target.to_ascii_lowercase().ends_with(".appimage")
    {
        target.rsplit('.').next().unwrap_or(&target)
    } else {
        target.as_str()
    };
    let stem = base
        .strip_suffix(".AppImage")
        .or_else(|| base.strip_suffix(".appimage"))
        .or_else(|| base.strip_suffix(".sh"))
        .or_else(|| base.strip_suffix(".bin"))
        .unwrap_or(base);
    stem.to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgramStatus {
    Empty,
    Ready(ResolvedProgram),
    NotFound,
    #[cfg_attr(not(unix), allow(dead_code))]
    NotExecutable(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedProgram {
    pub exe: PathBuf,
    pub base_args: Vec<String>,
}

/// Resolves a configured program string to an executable path and optional leading arguments.
/// Handles:
/// - Direct paths to binaries / AppImages / scripts (including paths containing spaces)
/// - Executables on `PATH` (e.g. `ryujinx`, `dolphin-emu`)
/// - Multi-token commands (e.g. `flatpak run org.ryujinx.Ryujinx`, `gamemoderun /path/to/emu`)
pub fn validate_program(program: &str) -> ProgramStatus {
    let trimmed = program.trim();
    if trimmed.is_empty() {
        return ProgramStatus::Empty;
    }
    let direct = Path::new(trimmed);
    if direct.is_file() {
        return check_executable(direct.to_path_buf(), Vec::new());
    }
    let tokens = split_args(trimmed);
    let Some((first, rest)) = tokens.split_first() else {
        return ProgramStatus::Empty;
    };
    let candidate = Path::new(first);
    if candidate.components().count() > 1 || candidate.is_absolute() {
        if candidate.is_file() {
            return check_executable(candidate.to_path_buf(), rest.to_vec());
        }
        return ProgramStatus::NotFound;
    }
    if let Some(found) = find_on_path(first) {
        return check_executable(found, rest.to_vec());
    }
    ProgramStatus::NotFound
}

fn check_executable(exe: PathBuf, base_args: Vec<String>) -> ProgramStatus {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(&exe) {
            if meta.permissions().mode() & 0o111 == 0 {
                return ProgramStatus::NotExecutable(exe);
            }
        }
    }
    ProgramStatus::Ready(ResolvedProgram { exe, base_args })
}

fn find_on_path(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Splits a command-line string into tokens, respecting single quotes, double quotes,
/// and backslash escapes.
pub fn split_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut has_token = false;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if in_single {
            if c == '\'' {
                in_single = false;
            } else {
                current.push(c);
            }
            continue;
        }
        if in_double {
            if c == '"' {
                in_double = false;
            } else if c == '\\' {
                if let Some(&next) = chars.peek() {
                    if matches!(next, '"' | '\\' | '$' | '`') {
                        current.push(chars.next().unwrap());
                        continue;
                    }
                }
                current.push(c);
            } else {
                current.push(c);
            }
            continue;
        }
        match c {
            '\'' => {
                in_single = true;
                has_token = true;
            }
            '"' => {
                in_double = true;
                has_token = true;
            }
            '\\' => {
                has_token = true;
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            }
            c if c.is_whitespace() => {
                if has_token {
                    args.push(std::mem::take(&mut current));
                    has_token = false;
                }
            }
            _ => {
                has_token = true;
                current.push(c);
            }
        }
    }
    if has_token {
        args.push(current);
    }
    args
}

/// Builds the OS command to launch `rom` with `emulator`.
pub fn build_command(
    emulator: &CustomEmulator,
    rom: &Path,
    fullscreen: bool,
) -> Result<std::process::Command, String> {
    let resolved = match validate_program(&emulator.program) {
        ProgramStatus::Ready(r) => r,
        ProgramStatus::Empty => {
            return Err(tr::tr!(
                "No emulator program is set. Choose one in Settings → Consoles."
            ));
        }
        ProgramStatus::NotFound => {
            return Err(tr::tr!(
                "RomP can't find {}. Check the path in Settings → Consoles.",
                emulator.display_name()
            ));
        }
        ProgramStatus::NotExecutable(path) => {
            return Err(tr::tr!(
                "{} is not marked executable. Run chmod +x on it to launch games.",
                path.display()
            ));
        }
    };
    let mut command = std::process::Command::new(&resolved.exe);
    command.args(&resolved.base_args);
    if fullscreen && !emulator.fullscreen_args.trim().is_empty() {
        command.args(split_args(&emulator.fullscreen_args));
    }
    let rom_dir = rom
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let rom_name = rom
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let rom_str = rom.to_string_lossy();
    let mut rom_used = false;
    for token in split_args(&emulator.args) {
        if token == "{rom}" {
            command.arg(rom);
            rom_used = true;
        } else if token == "{rom_dir}" {
            command.arg(rom.parent().unwrap_or_else(|| Path::new(".")));
        } else if token == "{rom_name}" {
            command.arg(rom.file_name().unwrap_or_default());
        } else {
            if token.contains("{rom}") {
                rom_used = true;
            }
            let expanded = token
                .replace("{rom}", &rom_str)
                .replace("{rom_dir}", &rom_dir)
                .replace("{rom_name}", &rom_name);
            command.arg(OsString::from(expanded));
        }
    }
    if !rom_used {
        command.arg(rom);
    }
    Ok(command)
}

/// Launches `rom` in a user-configured external emulator.
pub fn launch(
    emulator: &CustomEmulator,
    rom: &Path,
    fullscreen: bool,
    on_exit: impl FnOnce(Option<i32>, Vec<String>) + Send + 'static,
) -> Result<Running, String> {
    let command = build_command(emulator, rom, fullscreen)?;
    let label = emulator.display_name();
    let argv: Vec<String> = command
        .get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    tracing::info!(
        emulator = %label,
        program = %command.get_program().to_string_lossy(),
        args = ?argv,
        fullscreen,
        "launching custom emulator"
    );
    crate::external::launch_named(command, label, on_exit).map_err(|e| {
        tr::tr!(
            "Could not start {name}: {e}",
            name = emulator.display_name(),
            e
        )
    })
}

/// Popular RomM platform slugs and display names offered in Settings → Consoles
/// alongside every platform synced from the user's RomM server.
pub const KNOWN_PLATFORMS: &[(&str, &str)] = &[
    ("switch", "Nintendo Switch"),
    ("wiiu", "Wii U"),
    ("wii", "Wii"),
    ("ngc", "Nintendo GameCube"),
    ("3ds", "Nintendo 3DS"),
    ("new-nintendo-3ds", "New Nintendo 3DS"),
    ("nds", "Nintendo DS"),
    ("n64", "Nintendo 64"),
    ("snes", "Super Nintendo"),
    ("sfam", "Super Famicom"),
    ("nes", "Nintendo Entertainment System"),
    ("famicom", "Famicom"),
    ("fds", "Famicom Disk System"),
    ("gba", "Game Boy Advance"),
    ("gbc", "Game Boy Color"),
    ("gb", "Game Boy"),
    ("virtualboy", "Virtual Boy"),
    ("ps5", "PlayStation 5"),
    ("ps4", "PlayStation 4"),
    ("ps3", "PlayStation 3"),
    ("ps2", "PlayStation 2"),
    ("psx", "PlayStation"),
    ("psvita", "PlayStation Vita"),
    ("psp", "PlayStation Portable"),
    ("xboxone", "Xbox One"),
    ("xbox360", "Xbox 360"),
    ("xbox", "Xbox"),
    ("dc", "Dreamcast"),
    ("saturn", "Sega Saturn"),
    ("genesis", "Sega Genesis / Mega Drive"),
    ("segacd", "Sega CD"),
    ("sega32", "Sega 32X"),
    ("sms", "Sega Master System"),
    ("gamegear", "Sega Game Gear"),
    ("sg1000", "SG-1000"),
    ("tg16", "TurboGrafx-16"),
    ("turbografx-cd", "TurboGrafx-CD"),
    ("supergrafx", "SuperGrafx"),
    ("pc-fx", "PC-FX"),
    ("neo-geo-cd", "Neo Geo CD"),
    ("neo-geo-pocket", "Neo Geo Pocket"),
    ("neo-geo-pocket-color", "Neo Geo Pocket Color"),
    ("3do", "3DO"),
    ("jaguar", "Atari Jaguar"),
    ("atari-jaguar-cd", "Atari Jaguar CD"),
    ("lynx", "Atari Lynx"),
    ("atari2600", "Atari 2600"),
    ("atari5200", "Atari 5200"),
    ("atari7800", "Atari 7800"),
    ("atari800", "Atari 8-bit"),
    ("atari-st", "Atari ST"),
    ("wonderswan", "WonderSwan"),
    ("wonderswan-color", "WonderSwan Color"),
    ("colecovision", "ColecoVision"),
    ("intellivision", "Intellivision"),
    ("vectrex", "Vectrex"),
    ("odyssey-2", "Odyssey 2"),
    ("philips-cd-i", "Philips CD-i"),
    ("arcade", "Arcade"),
    ("dos", "DOS"),
    ("scummvm", "ScummVM"),
    ("amiga", "Amiga"),
    ("amiga-cd32", "Amiga CD32"),
    ("c64", "Commodore 64"),
    ("c128", "Commodore 128"),
    ("vic-20", "Commodore VIC-20"),
    ("msx", "MSX"),
    ("msx2", "MSX2"),
    ("zxs", "ZX Spectrum"),
    ("acpc", "Amstrad CPC"),
    ("pico", "PICO-8"),
    ("tic-80", "TIC-80"),
    ("win", "Windows"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_switch_and_other_popular_linux_emulators() {
        let ryujinx = CustomEmulator::from_program("/home/user/Apps/Ryujinx-1.2.appimage");
        assert_eq!(ryujinx.name, "Ryujinx");
        assert_eq!(ryujinx.args, "{rom}");
        assert_eq!(ryujinx.fullscreen_args, "--fullscreen");
        assert!(ryujinx.enabled);

        let eden = CustomEmulator::from_program("/opt/eden/Eden-Linux-x86_64.AppImage");
        assert_eq!(eden.name, "Eden");
        assert_eq!(eden.args, "-g {rom}");
        assert_eq!(eden.fullscreen_args, "-f");

        let citron = CustomEmulator::from_program("/usr/local/bin/citron");
        assert_eq!(citron.name, "Citron");
        assert_eq!(citron.args, "-g {rom}");
        assert_eq!(citron.fullscreen_args, "-f");

        let flatpak = CustomEmulator::from_program("flatpak run org.ryujinx.Ryujinx");
        assert_eq!(flatpak.name, "Ryujinx");
        assert_eq!(flatpak.fullscreen_args, "--fullscreen");

        let pcsx2 =
            CustomEmulator::from_program("/home/user/pcsx2-v2.0-linux-appimage-x64-Qt.AppImage");
        assert_eq!(pcsx2.name, "PCSX2");
        assert_eq!(pcsx2.args, "-batch -- {rom}");
        assert_eq!(pcsx2.fullscreen_args, "-fullscreen");

        let unknown = CustomEmulator::from_program("/opt/my-emu/CoolEmu.AppImage");
        assert_eq!(unknown.name, "CoolEmu");
        assert_eq!(unknown.args, "{rom}");
        assert_eq!(unknown.fullscreen_args, "");
    }

    #[test]
    fn splits_shell_style_arguments_preserving_quotes() {
        assert_eq!(
            split_args(r#"-f --title "Super Mario" 'path with spaces'"#),
            vec!["-f", "--title", "Super Mario", "path with spaces"]
        );
        assert_eq!(split_args(""), Vec::<String>::new());
        assert_eq!(
            split_args(r#"flatpak run org.ryujinx.Ryujinx"#),
            vec!["flatpak", "run", "org.ryujinx.Ryujinx"]
        );
    }

    #[test]
    fn round_trips_json_and_handles_invalid_input() {
        let mut map = CustomEmulators::new();
        map.insert(
            "switch".into(),
            CustomEmulator::from_program("/usr/bin/ryujinx"),
        );
        let json = to_json(&map);
        assert_eq!(from_json(Some(&json)), map);
        assert!(from_json(Some("not json")).is_empty());
        assert!(from_json(None).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn builds_command_with_fullscreen_and_substitutes_rom_path() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("eden.AppImage");
        std::fs::write(&exe, "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$0.args\"\n").unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();

        let emu = CustomEmulator::from_program(&exe.to_string_lossy());
        assert!(emu.is_usable());
        assert!(emu.is_active());

        let rom = dir.path().join("Mario Kart 8 Deluxe.nsp");
        let (tx, rx) = std::sync::mpsc::channel();
        let _running = launch(&emu, &rom, true, move |code, _| tx.send(code).unwrap()).unwrap();
        assert_eq!(
            rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap(),
            Some(0)
        );

        let passed = std::fs::read_to_string(dir.path().join("eden.AppImage.args")).unwrap();
        let passed: Vec<&str> = passed.lines().collect();
        assert_eq!(passed, vec!["-f", "-g", rom.to_str().unwrap()]);
    }

    #[cfg(unix)]
    #[test]
    fn non_executable_file_reports_clear_status() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("ryujinx.AppImage");
        std::fs::write(&exe, b"elf").unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o644)).unwrap();

        assert_eq!(
            validate_program(&exe.to_string_lossy()),
            ProgramStatus::NotExecutable(exe.clone())
        );
        let emu = CustomEmulator::from_program(&exe.to_string_lossy());
        assert!(!emu.is_usable());
        assert!(!emu.is_active());
    }
}
