//! Dedicated short-lived overlay process for the external emulator in-game menu.
//!
//! Spawning a fresh `--external-menu` child process per open avoids Wayland / Slint
//! secondary-window recreation and focus-stealing issues: every press of Guide opens a
//! clean window on top of the paused emulator, receives controller navigation over
//! stdin from the parent process (plus direct keyboard/mouse input), reports the chosen
//! item index over stdout, and exits cleanly.

use serde::{Deserialize, Serialize};
use slint::winit_030::winit::dpi::PhysicalPosition;
use slint::winit_030::winit::window::WindowLevel;
use slint::winit_030::WinitWindowAccessor;
use slint::{ComponentHandle, Model, ModelRc, Timer, VecModel};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuItemSpec {
    pub label: String,
    pub shortcut: String,
    pub icon_kind: i32,
    pub divider_before: bool,
    pub danger: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuInit {
    pub title: String,
    pub status: String,
    pub footer: String,
    pub items: Vec<MenuItemSpec>,
    pub focus: i32,
    pub appearance: u8,
    pub ui_scale: f32,
    pub rtl: bool,
    pub fullscreen_backdrop: bool,
}

/// Parent-side handle to the running `--external-menu` overlay child process.
pub struct Handle {
    stdin: Option<ChildStdin>,
    child: Arc<Mutex<Child>>,
}

impl Handle {
    /// Spawns a fresh overlay child process and calls `on_result` when the user
    /// picks an item (`Some(index)`) or dismisses / closes the menu (`None`).
    pub fn spawn(
        init: &MenuInit,
        on_result: impl FnOnce(Option<i32>) + Send + 'static,
    ) -> std::io::Result<Self> {
        let exe = std::env::current_exe()?;
        let mut child = Command::new(exe)
            .arg("--external-menu")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;

        let mut stdin = child.stdin.take().expect("overlay stdin is piped");
        let stdout = child.stdout.take().expect("overlay stdout is piped");
        let line = serde_json::to_string(init)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        writeln!(stdin, "{line}")?;
        stdin.flush()?;

        let child = Arc::new(Mutex::new(child));
        let waiter = child.clone();
        std::thread::Builder::new()
            .name("external-menu-wait".into())
            .spawn(move || {
                let mut choice = None;
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    if let Some(rest) = line.strip_prefix("activate:") {
                        if let Ok(index) = rest.trim().parse::<i32>() {
                            choice = Some(index);
                            break;
                        }
                    } else if line.trim() == "dismiss" {
                        break;
                    }
                }
                // Reap the child process cleanly so we never leave zombies.
                let deadline = std::time::Instant::now() + Duration::from_millis(500);
                while std::time::Instant::now() < deadline {
                    if !matches!(waiter.lock().unwrap().try_wait(), Ok(None)) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
                if matches!(waiter.lock().unwrap().try_wait(), Ok(None)) {
                    let _ = waiter.lock().unwrap().kill();
                    let _ = waiter.lock().unwrap().wait();
                }
                on_result(choice);
            })?;

        Ok(Self {
            stdin: Some(stdin),
            child,
        })
    }

    /// Forwards a controller navigation command (`up`, `down`, `activate`, `dismiss`) to the overlay.
    pub fn send(&mut self, cmd: &str) {
        if let Some(stdin) = self.stdin.as_mut() {
            if writeln!(stdin, "{cmd}").is_err() || stdin.flush().is_err() {
                self.stdin = None;
            }
        }
    }

    /// Asks the overlay process to exit cleanly, killing it if it doesn't exit promptly.
    pub fn dismiss(&mut self) {
        self.send("dismiss");
        // Closing stdin signals EOF to the child's stdin watcher as a second exit guarantee.
        self.stdin.take();
        let child = self.child.clone();
        std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + Duration::from_millis(300);
            while std::time::Instant::now() < deadline {
                if !matches!(child.lock().unwrap().try_wait(), Ok(None)) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let _ = child.lock().unwrap().kill();
            let _ = child.lock().unwrap().wait();
        });
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.stdin.take();
        if let Ok(mut guard) = self.child.lock() {
            if matches!(guard.try_wait(), Ok(None)) {
                let _ = guard.kill();
                let _ = guard.wait();
            }
        }
    }
}

/// Entry point for `romp --external-menu`.
pub fn run() -> anyhow::Result<()> {
    let mut first_line = String::new();
    {
        let stdin = std::io::stdin();
        stdin.lock().read_line(&mut first_line)?;
    }
    let init: MenuInit = serde_json::from_str(first_line.trim())?;

    slint::BackendSelector::new().select()?;
    let ext = crate::ExternalMenuWindow::new()?;
    ext.global::<crate::Locale>().set_rtl(init.rtl);
    ext.global::<crate::Palette>()
        .set_color_scheme(match init.appearance {
            1 => slint::language::ColorScheme::Light,
            2 => slint::language::ColorScheme::Dark,
            _ => slint::language::ColorScheme::Unknown,
        });
    ext.set_backdrop(init.fullscreen_backdrop);
    ext.set_game_title(init.title.into());
    ext.set_status_label(init.status.into());
    ext.set_footer(init.footer.into());
    let items: Vec<crate::QuickMenuItem> = init
        .items
        .into_iter()
        .map(|item| crate::QuickMenuItem {
            label: item.label.into(),
            shortcut: item.shortcut.into(),
            icon_kind: item.icon_kind,
            divider_before: item.divider_before,
            danger: item.danger,
        })
        .collect();
    let count = items.len() as i32;
    ext.set_items(ModelRc::new(VecModel::from(items)));
    ext.set_focus_index(init.focus.clamp(0, (count - 1).max(0)));

    let reported = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let finish = {
        let reported = reported.clone();
        move |line: String| {
            if !reported.swap(true, std::sync::atomic::Ordering::SeqCst) {
                let mut out = std::io::stdout().lock();
                let _ = writeln!(out, "{line}");
                let _ = out.flush();
            }
            let _ = slint::quit_event_loop();
        }
    };

    {
        let finish = finish.clone();
        ext.on_activate(move |i| finish(format!("activate:{i}")));
    }
    {
        let finish = finish.clone();
        ext.on_dismiss(move || finish("dismiss".to_string()));
    }
    {
        let weak = ext.as_weak();
        let finish = finish.clone();
        ext.on_nav_key(move |action| {
            let Some(ext) = weak.upgrade() else { return };
            handle_action(&ext, action.as_str(), &finish);
        });
    }
    {
        let finish = finish.clone();
        ext.window().on_close_requested(move || {
            finish("dismiss".to_string());
            slint::CloseRequestResponse::HideWindow
        });
    }

    // Listen for controller commands forwarded from the parent process over stdin.
    {
        let weak = ext.as_weak();
        let finish = finish.clone();
        std::thread::Builder::new()
            .name("external-menu-stdin".into())
            .spawn(move || {
                let stdin = std::io::stdin();
                for line in stdin.lock().lines().map_while(Result::ok) {
                    let cmd = line.trim().to_string();
                    if cmd.is_empty() {
                        continue;
                    }
                    let weak = weak.clone();
                    let finish = finish.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ext) = weak.upgrade() {
                            handle_action(&ext, &cmd, &finish);
                        }
                    });
                }
                // Parent closed stdin or exited: close the overlay cleanly.
                let _ = slint::invoke_from_event_loop(move || {
                    finish("dismiss".to_string());
                });
            })?;
    }

    let fullscreen_backdrop = init.fullscreen_backdrop;
    let ui_scale = init.ui_scale;
    let weak = ext.as_weak();
    Timer::single_shot(Duration::ZERO, move || {
        let Some(ext) = weak.upgrade() else { return };
        crate::scale::set_factor(ui_scale);
        if ext.show().is_err() {
            let _ = slint::quit_event_loop();
            return;
        }
        crate::scale::track(&ext);
        if fullscreen_backdrop {
            ext.window().set_fullscreen(true);
        }
        let weak = ext.as_weak();
        Timer::single_shot(Duration::from_millis(20), move || {
            promote_window(&weak, fullscreen_backdrop, 6);
        });
    });

    slint::run_event_loop()?;
    let _ = ext.hide();
    Ok(())
}

fn handle_action(ext: &crate::ExternalMenuWindow, action: &str, finish: &impl Fn(String)) {
    let count = ext.get_items().row_count() as i32;
    match action {
        "up" if count > 0 => {
            let next = (ext.get_focus_index() - 1).rem_euclid(count);
            ext.set_focus_index(next);
        }
        "down" if count > 0 => {
            let next = (ext.get_focus_index() + 1).rem_euclid(count);
            ext.set_focus_index(next);
        }
        "activate" | "confirm" if count > 0 => {
            let idx = ext.get_focus_index().clamp(0, count - 1);
            finish(format!("activate:{idx}"));
        }
        "dismiss" | "back" | "quick-menu" => {
            finish("dismiss".to_string());
        }
        _ => {}
    }
}

fn promote_window(weak: &slint::Weak<crate::ExternalMenuWindow>, fullscreen: bool, retries: u8) {
    let Some(ext) = weak.upgrade() else { return };
    let promoted = ext
        .window()
        .with_winit_window(|w| {
            w.set_window_level(WindowLevel::AlwaysOnTop);
            if !fullscreen {
                if let Some(monitor) = w.current_monitor() {
                    let pos = monitor.position();
                    let msize = monitor.size();
                    let wsize = w.outer_size();
                    let x = pos.x + ((msize.width as i32 - wsize.width as i32) / 2).max(0);
                    let y = pos.y + ((msize.height as i32 - wsize.height as i32) / 2).max(0);
                    w.set_outer_position(PhysicalPosition::new(x, y));
                }
            }
            w.focus_window();
        })
        .is_some();
    if !promoted && retries > 0 {
        let weak = weak.clone();
        Timer::single_shot(Duration::from_millis(30), move || {
            promote_window(&weak, fullscreen, retries - 1);
        });
    }
}
