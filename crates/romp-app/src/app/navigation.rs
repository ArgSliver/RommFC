use super::{on_ui, with_controller, Controller, SCREEN_GAME, SCREEN_LIBRARY, SCREEN_SETTINGS};
use crate::gamepads::Button;
use crate::gettext_noop;
use crate::i18n::translate;
use crate::input::{A, B, DOWN, L, LEFT, R, RIGHT, SELECT, START, UP, X, Y};
use crate::mapping::BUTTONS;
use crate::navigation::{move_in_grid, Dir};
use crate::pad_labels::{badge, Badge, Family};
use slint::winit_030::WinitWindowAccessor;
use slint::ComponentHandle;
use slint::{Model, ModelRc, Timer, TimerMode, VecModel};
use std::time::{Duration, Instant};

const SETTINGS_SECTIONS: i32 = 6;
const GENERAL_SETTINGS_ROWS: i32 = 12;
const DPAD: u16 = 1 << UP | 1 << DOWN | 1 << LEFT | 1 << RIGHT;
const GAME_SCROLL_STEP: f32 = 140.0;
const GAME_ACTION_PRIMARY: i32 = 0;
const GAME_ACTION_EMULATOR: i32 = 1;
const GAME_ACTION_DELETE: i32 = 2;
const GAME_ACTION_FAVORITE: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QuickAction {
    Resume,
    CloseGame,
    Library,
    Settings,
    Consoles,
    ToggleConsoleMode,
    Quit,
}

impl Controller {
    pub(super) fn start_navigation(&self) {
        let timer = Timer::default();
        timer.start(TimerMode::Repeated, Duration::from_millis(16), || {
            with_controller(|c| c.nav_tick());
        });
        *self.nav_timer.borrow_mut() = Some(timer);
    }

    fn nav_tick(&self) {
        if self.re_presenting.get() || self.menu_combo_capturing.get() {
            self.menu_combo.set(false);
            self.nav_repeat.borrow_mut().update(0, DPAD, Instant::now());
            return;
        }
        let running_core = matches!(
            self.running.borrow().as_ref(),
            Some(crate::play::RunningGame::Core(_))
        );
        if running_core {
            // Built-in libretro cores already handle Guide / Select+Start with their own GameMenu.
            self.menu_combo.set(false);
            self.nav_repeat.borrow_mut().update(0, DPAD, Instant::now());
            return;
        }
        let running_external = matches!(
            self.running.borrow().as_ref(),
            Some(crate::play::RunningGame::External(_))
        );
        let (inputs, family) = {
            let mut gamepads = self.gamepads.borrow_mut();
            gamepads.poll();
            let mappings = self.mappings.borrow();
            let inputs = gamepads.states(&mappings, false);
            let family =
                (!inputs.is_empty()).then(|| gamepads.family_in_use(&mappings).unwrap_or_default());
            (inputs, family)
        };
        let combo = inputs.iter().any(|p| p.opens_menu);
        let combo_pressed = rising_edge(&self.menu_combo, combo);

        if combo_pressed {
            let remap_open = self.ui().is_some_and(|ui| ui.get_remap_open());
            if !remap_open {
                self.toggle_quick_menu(family);
            }
            self.nav_repeat.borrow_mut().update(0, DPAD, Instant::now());
            return;
        }

        if running_external && !self.quick_menu_open.get() {
            self.nav_repeat.borrow_mut().update(0, DPAD, Instant::now());
            return;
        }

        if !running_external {
            if let Some(ui) = self.ui() {
                let connected = !inputs.is_empty();
                if ui.get_pad_connected() != connected {
                    ui.set_pad_connected(connected);
                }
            }
            self.update_pad_hints(family);
        }

        let buttons = inputs.iter().fold(0u16, |b, p| b | p.menu.buttons);
        let pressed = self
            .nav_repeat
            .borrow_mut()
            .update(buttons, DPAD, Instant::now());
        let mut handled = false;
        for (button, _) in BUTTONS {
            if pressed & 1 << button != 0 {
                self.nav_button(button);
                handled = true;
            }
        }
        if handled && !running_external {
            if let Some(ui) = self.ui() {
                ui.window()
                    .with_winit_window(slint::winit_030::winit::window::Window::request_redraw);
            }
        }
    }

    fn update_pad_hints(&self, family: Option<Family>) {
        let Some(ui) = self.ui() else { return };
        let console_mode = self.prefs.get().console_mode;
        let effective_family = family.or_else(|| console_mode.then_some(Family::Xbox));
        let menu_combo = self.mappings.borrow().menu_combo();
        let hints = match effective_family {
            Some(family)
                if !ui.get_dialog_open() && !ui.get_remap_open() && !ui.get_quick_menu_open() =>
            {
                hints(
                    ui.get_screen(),
                    family,
                    shoulder_menu(&ui),
                    console_mode,
                    ui.get_game_needs_emulator(),
                    &menu_combo,
                )
            }
            _ => Vec::new(),
        };
        if *self.pad_hints.borrow() == hints {
            return;
        }
        let rows: Vec<crate::PadHint> = hints
            .iter()
            .map(|(keys, action)| crate::PadHint {
                keys: ModelRc::new(VecModel::from(
                    keys.iter().map(|k| pad_key(*k)).collect::<Vec<_>>(),
                )),
                action: translate(action).into(),
            })
            .collect();
        ui.set_pad_hints(ModelRc::new(VecModel::from(rows)));
        *self.pad_hints.borrow_mut() = hints;
    }

    pub(super) fn mouse_back(&self, window: slint::winit_030::winit::window::WindowId) {
        let Some(ui) = self.ui() else { return };
        if crate::mouse::window_id(ui.window()) != Some(window)
            || ui.get_dialog_open()
            || ui.get_remap_open()
            || ui.get_quick_menu_open()
        {
            return;
        }
        if matches!(ui.get_screen(), SCREEN_GAME | SCREEN_SETTINGS) {
            self.back_to_library();
        }
    }

    /// Keyboard shortcuts routed from Slint for Console Mode and quick navigation.
    pub(super) fn nav_key_action(&self, action: &str) {
        if self.menu_combo_capturing.get() {
            if action == "back" {
                self.cancel_menu_combo_capture();
            }
            return;
        }
        match action {
            "toggle-console" => self.set_console_mode(!self.prefs.get().console_mode),
            "quick-menu" => self.toggle_quick_menu(None),
            "up" => self.nav_button(UP),
            "down" => self.nav_button(DOWN),
            "left" => self.nav_button(LEFT),
            "right" => self.nav_button(RIGHT),
            "confirm" => self.nav_button(A),
            "back" => self.nav_button(B),
            "prev-tab" => self.nav_button(L),
            "next-tab" => self.nav_button(R),
            _ => {}
        }
    }

    fn nav_button(&self, button: u32) {
        let button = crate::mapping::as_seen(button, crate::i18n::rtl());
        let Some(ui) = self.ui() else { return };
        if self.quick_menu_open.get() {
            match button {
                UP => self.step_quick_menu(-1),
                DOWN => self.step_quick_menu(1),
                A => {
                    if let Some(handle) = self.external_menu.borrow_mut().as_mut() {
                        handle.send("activate");
                    } else {
                        self.activate_quick_menu(self.quick_menu_focus.get());
                    }
                }
                B | START => self.close_quick_menu(true),
                _ => {}
            }
            return;
        }
        if ui.get_about_open() {
            if button == B {
                ui.set_about_open(false);
            }
            return;
        }
        if ui.get_whats_new_open() {
            if button == B {
                ui.set_whats_new_open(false);
            }
            return;
        }
        if ui.get_dialog_open() {
            if button == B {
                self.close_dialog();
            } else if button == A && !ui.get_dialog_asks_name() {
                self.dialog_accepted(ui.get_dialog_value().to_string());
            }
            return;
        }
        if ui.get_remap_open() {
            if button == B && self.remap_waiting.get().is_none() {
                self.remap_close();
            }
            return;
        }
        match (ui.get_screen(), button) {
            (SCREEN_LIBRARY, UP) => self.move_card(Dir::Up),
            (SCREEN_LIBRARY, DOWN) => self.move_card(Dir::Down),
            (SCREEN_LIBRARY, LEFT) => self.move_card(Dir::Left),
            (SCREEN_LIBRARY, RIGHT) => self.move_card(Dir::Right),
            (SCREEN_LIBRARY, A) => {
                let id = self
                    .nav_card
                    .get()
                    .and_then(|i| self.library.borrow().games.get(i).map(|g| g.id));
                if let Some(id) = id {
                    self.open_game(id);
                }
            }
            (SCREEN_LIBRARY, L) => self.step_sidebar(-1),
            (SCREEN_LIBRARY, R) => self.step_sidebar(1),
            (SCREEN_LIBRARY, START) => self.open_settings(),
            (SCREEN_LIBRARY, SELECT) => self.set_console_mode(!self.prefs.get().console_mode),
            (SCREEN_LIBRARY, X) => {
                if !self.offline.get() {
                    self.set_downloaded_only(!ui.get_downloaded_only());
                }
            }
            (SCREEN_LIBRARY, Y) => self.surprise(),
            (SCREEN_GAME, LEFT) => {
                self.step_game_focus(if crate::i18n::rtl() { 1 } else { -1 });
            }
            (SCREEN_GAME, RIGHT) => {
                self.step_game_focus(if crate::i18n::rtl() { -1 } else { 1 });
            }
            (SCREEN_GAME, A) => self.activate_game_focus(),
            (SCREEN_GAME, X) => {
                if ui.get_can_edit_collections() {
                    self.toggle_favorite();
                }
            }
            (SCREEN_GAME, Y) => self.configure_game_emulator(),
            (SCREEN_GAME, UP) => {
                let next = (ui.get_game_scroll() + GAME_SCROLL_STEP).min(0.0);
                ui.set_game_scroll(next);
            }
            (SCREEN_GAME, DOWN) => {
                let next = ui.get_game_scroll() - GAME_SCROLL_STEP;
                ui.set_game_scroll(next);
            }
            (SCREEN_GAME, L | R) => match shoulder_menu(&ui) {
                Some(Menu::Versions) => {
                    let count = ui.get_game_versions().row_count();
                    if let Some(index) = version_step(button, ui.get_game_version_index(), count) {
                        self.choose_version(index);
                    }
                }
                Some(Menu::Files) => {
                    let count = ui.get_game_files().row_count();
                    if let Some(index) = version_step(button, ui.get_game_file_index(), count) {
                        self.choose_file(index);
                    }
                }
                None => {}
            },
            (SCREEN_GAME | SCREEN_SETTINGS, B) => self.back_to_library(),
            (SCREEN_SETTINGS, L | R) => {
                let step = tab_step(button, crate::i18n::rtl());
                let section = (ui.get_settings_section() + step).rem_euclid(SETTINGS_SECTIONS);
                ui.set_settings_section(section);
                self.settings_section_changed(section);
            }
            (SCREEN_SETTINGS, UP) => self.step_settings_focus(-1),
            (SCREEN_SETTINGS, DOWN) => self.step_settings_focus(1),
            (SCREEN_SETTINGS, LEFT) => self.adjust_settings_focus(-1),
            (SCREEN_SETTINGS, RIGHT) => self.adjust_settings_focus(1),
            (SCREEN_SETTINGS, A) => self.activate_settings_focus(),
            (SCREEN_SETTINGS, X) if ui.get_settings_section() == 4 => {
                let next = !self.console_filter_all.get();
                ui.set_settings_console_filter_all(next);
                self.console_filter_changed(next);
            }
            _ => {}
        }
    }

    fn available_game_actions(&self, ui: &crate::AppWindow) -> Vec<i32> {
        let mut actions = Vec::with_capacity(4);
        let has_primary = ui.get_game_needs_emulator()
            || ui.get_game_busy()
            || (ui.get_game_playable() && (ui.get_game_downloaded() || ui.get_game_can_download()));
        if has_primary {
            actions.push(GAME_ACTION_PRIMARY);
        }
        if !ui.get_game_needs_emulator() {
            actions.push(GAME_ACTION_EMULATOR);
        }
        if ui.get_game_downloaded() && !ui.get_game_in_library() && !ui.get_game_busy() {
            actions.push(GAME_ACTION_DELETE);
        }
        if ui.get_show_collections() && ui.get_can_edit_collections() {
            actions.push(GAME_ACTION_FAVORITE);
        }
        actions
    }

    pub(super) fn clamp_game_focus(&self) {
        let Some(ui) = self.ui() else { return };
        let actions = self.available_game_actions(&ui);
        let current = self.game_focus.get();
        let next = if actions.contains(&current) {
            current
        } else {
            actions.first().copied().unwrap_or(GAME_ACTION_PRIMARY)
        };
        self.game_focus.set(next);
        ui.set_game_focus(next);
    }

    fn step_game_focus(&self, delta: i32) {
        let Some(ui) = self.ui() else { return };
        let actions = self.available_game_actions(&ui);
        let Some(next) = step_action_in_list(&actions, self.game_focus.get(), delta) else {
            return;
        };
        self.game_focus.set(next);
        ui.set_game_focus(next);
    }

    fn activate_game_focus(&self) {
        let Some(ui) = self.ui() else { return };
        let actions = self.available_game_actions(&ui);
        let current = self.game_focus.get();
        let action = if actions.contains(&current) {
            current
        } else {
            actions.first().copied().unwrap_or(GAME_ACTION_PRIMARY)
        };
        match action {
            GAME_ACTION_PRIMARY => {
                if ui.get_game_busy() {
                    self.cancel_download();
                } else if ui.get_game_downloaded() {
                    self.play_game();
                } else if ui.get_game_needs_emulator() {
                    self.configure_game_emulator();
                } else if ui.get_game_playable() && ui.get_game_can_download() {
                    self.download_game();
                }
            }
            GAME_ACTION_EMULATOR => self.configure_game_emulator(),
            GAME_ACTION_DELETE => self.delete_game(),
            GAME_ACTION_FAVORITE => self.toggle_favorite(),
            _ => {}
        }
    }

    fn settings_row_count(&self, ui: &crate::AppWindow) -> i32 {
        match ui.get_settings_section() {
            0 => GENERAL_SETTINGS_ROWS,
            2 => 3,
            4 => ui.get_settings_consoles().row_count() as i32,
            5 => ui.get_settings_looks().row_count() as i32,
            _ => 0,
        }
    }

    fn step_settings_focus(&self, delta: i32) {
        let Some(ui) = self.ui() else { return };
        let count = self.settings_row_count(&ui);
        if count <= 0 {
            return;
        }
        let current = self.settings_focus.get();
        let next = if current < 0 {
            0
        } else {
            (current + delta).clamp(0, count - 1)
        };
        self.settings_focus.set(next);
        ui.set_settings_focus(next);
    }

    fn adjust_settings_focus(&self, delta: i32) {
        let Some(ui) = self.ui() else { return };
        let focus = self.settings_focus.get();
        if focus < 0 {
            self.step_settings_focus(0);
            return;
        }
        match ui.get_settings_section() {
            0 => {
                match focus {
                    0 => {
                        let next = i32::from(ui.get_pref_console_mode() == 0);
                        ui.set_pref_console_mode(next);
                    }
                    1 => ui.set_pref_pause_unfocused(!ui.get_pref_pause_unfocused()),
                    2 => ui.set_pref_resume(!ui.get_pref_resume()),
                    3 => ui.set_pref_fullscreen(!ui.get_pref_fullscreen()),
                    4 => ui.set_pref_keep_unpacked_discs(!ui.get_pref_keep_unpacked_discs()),
                    5 => {
                        let next = (ui.get_pref_volume() + delta as f32 * 10.0).clamp(0.0, 100.0);
                        ui.set_pref_volume(next);
                    }
                    6 => {
                        let next =
                            (ui.get_pref_mouse_speed() + delta as f32 * 20.0).clamp(10.0, 300.0);
                        ui.set_pref_mouse_speed(next);
                    }
                    7 => {
                        let next = (ui.get_pref_ui_scale() + delta).rem_euclid(3);
                        ui.set_pref_ui_scale(next);
                    }
                    8 => {
                        let count = ui.get_pref_languages().row_count().max(1) as i32;
                        let next = (ui.get_pref_language() + delta).rem_euclid(count);
                        ui.set_pref_language(next);
                    }
                    9 => {
                        let next = (ui.get_pref_appearance() + delta).rem_euclid(3);
                        ui.set_pref_appearance(next);
                    }
                    10 => {
                        let next = (ui.get_pref_console_order() + delta).rem_euclid(3);
                        ui.set_pref_console_order(next);
                    }
                    11 => ui.set_pref_check_updates(!ui.get_pref_check_updates()),
                    _ => return,
                }
                self.prefs_changed();
            }
            2 => match focus {
                0 => {
                    ui.set_pref_nintendo_labels(!ui.get_pref_nintendo_labels());
                    self.controller_options_changed();
                }
                1 => {
                    ui.set_pref_stick_dpad(!ui.get_pref_stick_dpad());
                    self.controller_options_changed();
                }
                2 => {
                    let count = super::settings::MENU_COMBO_PRESETS.len() as i32;
                    let current = ui.get_pref_menu_combo_index();
                    let next = if current >= count {
                        if delta > 0 {
                            0
                        } else {
                            count - 1
                        }
                    } else {
                        (current + delta).rem_euclid(count)
                    };
                    self.menu_combo_preset_changed(next);
                }
                _ => {}
            },
            4 => {
                let consoles = ui.get_settings_consoles();
                let Some(group) = consoles.row_data(focus as usize) else {
                    return;
                };
                let count = group.emulator_choices.row_count() as i32;
                if count > 1 {
                    let next = (group.emulator_index + delta).rem_euclid(count);
                    self.console_emulator_changed(group.slug.to_string(), next);
                }
            }
            5 => {
                let looks = ui.get_settings_looks();
                let Some(console) = looks.row_data(focus as usize) else {
                    return;
                };
                if let Some(setting) = console.settings.row_data(0) {
                    let count = setting.choices.row_count() as i32;
                    if count > 1 {
                        let next = (setting.current + delta).rem_euclid(count);
                        self.look_setting_changed(console.slug.to_string(), 0, next);
                    }
                }
            }
            _ => {}
        }
    }

    fn activate_settings_focus(&self) {
        let Some(ui) = self.ui() else { return };
        let focus = self.settings_focus.get();
        if focus < 0 {
            self.step_settings_focus(0);
            return;
        }
        if ui.get_settings_section() == 2 && focus == 2 {
            self.toggle_menu_combo_capture();
            return;
        }
        if ui.get_settings_section() == 4 {
            let consoles = ui.get_settings_consoles();
            if let Some(group) = consoles.row_data(focus as usize) {
                if group.use_custom {
                    self.choose_custom_emulator_program(group.slug.to_string());
                    return;
                }
            }
        }
        self.adjust_settings_focus(1);
    }

    fn move_card(&self, dir: Dir) {
        let (total, columns) = {
            let lib = self.library.borrow();
            (lib.games.len(), lib.columns)
        };
        if total == 0 {
            return;
        }
        let next = match self.nav_card.get() {
            Some(current) => move_in_grid(current, total, columns, dir),
            None => 0,
        };
        self.focus_card(Some(next));
    }

    pub(super) fn focus_card(&self, index: Option<usize>) {
        let previous = self.nav_card.replace(index);
        for (i, focused) in [(previous, false), (index, true)] {
            let Some(i) = i else { continue };
            let id = self.library.borrow().games.get(i).map(|g| g.id);
            if let Some(id) = id {
                self.set_card_focused(id, focused);
            }
        }
        if let (Some(ui), Some(i)) = (self.ui(), index) {
            let lib = self.library.borrow();
            let row = i / lib.columns.max(1);
            if let Some((top, bottom)) = crate::grid::row_span(&lib.shelves, row) {
                ui.set_grid_focus_top(top);
                ui.set_grid_focus_bottom(bottom);
            }
            ui.set_grid_focus_row(row as i32);
        }
    }

    pub(super) fn step_sidebar(&self, step: i32) {
        let Some(ui) = self.ui() else { return };
        let keys: Vec<String> = ui
            .get_sidebar()
            .iter()
            .filter(|e| !e.header && !e.note)
            .map(|e| e.key.to_string())
            .collect();
        if keys.is_empty() {
            return;
        }
        let current = keys
            .iter()
            .position(|k| *k == *self.selected.borrow())
            .unwrap_or(0) as i32;
        let next = (current + step).rem_euclid(keys.len() as i32) as usize;
        self.nav_card.set(None);
        self.select(keys[next].clone());
        self.focus_card(Some(0));
    }

    pub(super) fn toggle_quick_menu(&self, family: Option<Family>) {
        if self.quick_menu_open.get() {
            self.close_quick_menu(true);
        } else {
            self.open_quick_menu(family);
        }
    }

    fn guide_footer(&self, family: Option<Family>) -> String {
        let combo = self.mappings.borrow().menu_combo();
        guide_footer_text(family, &combo)
    }

    fn open_quick_menu(&self, family: Option<Family>) {
        self.quick_menu_open.set(true);
        self.quick_menu_focus.set(0);
        let running_external = matches!(
            self.running.borrow().as_ref(),
            Some(crate::play::RunningGame::External(_))
        );
        if running_external {
            self.open_external_menu(family);
            return;
        }
        self.refresh_quick_menu_with_family(family);
        if let Some(ui) = self.ui() {
            ui.set_quick_menu_open(true);
        }
    }

    fn open_external_menu(&self, family: Option<Family>) {
        self.close_external_menu();
        let gen = self.external_menu_gen.get().wrapping_add(1);
        self.external_menu_gen.set(gen);

        // Freeze the external emulator's process group so controller navigation
        // in the overlay cannot bleed through into the running game.
        if let Some(running) = self.running.borrow().as_ref() {
            running.pause();
        }

        let (title, status, footer, specs, focus) = self.build_quick_menu_data(family, true);
        let prefs = self.prefs.get();
        let fullscreen_backdrop = std::env::var_os("WAYLAND_DISPLAY").is_some()
            && (prefs.launches_fullscreen()
                || self.ui().is_some_and(|u| u.window().is_fullscreen()));
        let init = crate::external_menu::MenuInit {
            title,
            status,
            footer,
            items: specs,
            focus,
            appearance: prefs.appearance,
            ui_scale: prefs.scale_factor(),
            rtl: crate::i18n::rtl(),
            fullscreen_backdrop,
        };

        tracing::info!(
            gen,
            fullscreen_backdrop,
            "opening external emulator menu overlay"
        );
        match crate::external_menu::Handle::spawn(&init, move |choice| {
            on_ui(move |c| c.external_menu_finished(gen, choice));
        }) {
            Ok(handle) => {
                *self.external_menu.borrow_mut() = Some(handle);
            }
            Err(e) => {
                tracing::warn!("could not spawn external game menu overlay: {e}");
                self.refresh_quick_menu_with_family(family);
                if let Some(ui) = self.ui() {
                    ui.set_quick_menu_open(true);
                    let _ = ui.show();
                }
            }
        }
    }

    fn external_menu_finished(&self, gen: u64, choice: Option<i32>) {
        if self.external_menu_gen.get() != gen {
            return;
        }
        self.external_menu.borrow_mut().take();
        self.quick_menu_open.set(false);
        tracing::info!(gen, ?choice, "external emulator menu overlay closed");
        if let Some(index) = choice {
            self.activate_quick_menu(index);
        } else if let Some(running) = self.running.borrow().as_ref() {
            running.resume();
        }
    }

    pub(super) fn close_external_menu(&self) {
        self.external_menu_gen
            .set(self.external_menu_gen.get().wrapping_add(1));
        if let Some(mut handle) = self.external_menu.borrow_mut().take() {
            handle.dismiss();
        }
    }

    pub(super) fn close_quick_menu(&self, resume_game: bool) {
        self.quick_menu_open.set(false);
        self.close_external_menu();
        if let Some(ui) = self.ui() {
            ui.set_quick_menu_open(false);
        }
        if resume_game {
            if let Some(running) = self.running.borrow().as_ref() {
                running.resume();
            }
        }
    }

    fn quick_menu_actions(&self) -> Vec<QuickAction> {
        let running = self.running.borrow().is_some();
        let screen = self.ui().map_or(SCREEN_LIBRARY, |ui| ui.get_screen());
        let mut actions = Vec::with_capacity(7);
        actions.push(QuickAction::Resume);
        if running || screen != SCREEN_LIBRARY {
            actions.push(QuickAction::Library);
        }
        actions.push(QuickAction::Settings);
        actions.push(QuickAction::Consoles);
        actions.push(QuickAction::ToggleConsoleMode);
        if running {
            actions.push(QuickAction::CloseGame);
        }
        actions.push(QuickAction::Quit);
        actions
    }

    fn build_quick_menu_data(
        &self,
        family: Option<Family>,
        paused_external: bool,
    ) -> (
        String,
        String,
        String,
        Vec<crate::external_menu::MenuItemSpec>,
        i32,
    ) {
        let running = self.running.borrow().is_some();
        let playing_title = self
            .playing
            .borrow()
            .as_ref()
            .map(|g| g.title.clone())
            .unwrap_or_default();
        let emu_name = self.external_emulator_name.borrow().clone();
        let console_mode = self.prefs.get().console_mode;
        let actions = self.quick_menu_actions();
        let specs: Vec<crate::external_menu::MenuItemSpec> = actions
            .iter()
            .map(|action| match action {
                QuickAction::Resume => crate::external_menu::MenuItemSpec {
                    label: if running {
                        translate("Resume")
                    } else {
                        translate("Close menu")
                    },
                    shortcut: "Esc".into(),
                    icon_kind: 0,
                    divider_before: false,
                    danger: false,
                },
                QuickAction::Library => crate::external_menu::MenuItemSpec {
                    label: translate("Back to RommFC menu"),
                    shortcut: String::new(),
                    icon_kind: 1,
                    divider_before: true,
                    danger: false,
                },
                QuickAction::Settings => crate::external_menu::MenuItemSpec {
                    label: translate("Settings…"),
                    shortcut: String::new(),
                    icon_kind: 2,
                    divider_before: !running
                        && self.ui().is_some_and(|u| u.get_screen() == SCREEN_LIBRARY),
                    danger: false,
                },
                QuickAction::Consoles => crate::external_menu::MenuItemSpec {
                    label: translate("Console emulators…"),
                    shortcut: String::new(),
                    icon_kind: 3,
                    divider_before: false,
                    danger: false,
                },
                QuickAction::ToggleConsoleMode => crate::external_menu::MenuItemSpec {
                    label: if console_mode {
                        translate("Switch to Desktop mode")
                    } else {
                        translate("Switch to Console mode")
                    },
                    shortcut: "F11".into(),
                    icon_kind: if console_mode { 5 } else { 4 },
                    divider_before: false,
                    danger: false,
                },
                QuickAction::CloseGame => crate::external_menu::MenuItemSpec {
                    label: translate("Quit game"),
                    shortcut: String::new(),
                    icon_kind: 6,
                    divider_before: true,
                    danger: true,
                },
                QuickAction::Quit => crate::external_menu::MenuItemSpec {
                    label: translate("Quit RommFC"),
                    shortcut: String::new(),
                    icon_kind: 6,
                    divider_before: !running,
                    danger: true,
                },
            })
            .collect();
        let max = (specs.len() as i32 - 1).max(0);
        let focus = self.quick_menu_focus.get().clamp(0, max);
        self.quick_menu_focus.set(focus);
        let title = if running && !playing_title.is_empty() {
            playing_title
        } else {
            translate("RommFC")
        };
        let state_word = if paused_external {
            translate("Paused")
        } else {
            translate("Running")
        };
        let status = if running {
            if emu_name.is_empty() {
                state_word
            } else {
                format!("{emu_name} · {state_word}")
            }
        } else if console_mode {
            translate("Console Mode")
        } else {
            translate("Desktop Mode")
        };
        let footer = self.guide_footer(family);
        (title, status, footer, specs, focus)
    }

    pub(super) fn refresh_quick_menu(&self) {
        self.refresh_quick_menu_with_family(None);
    }

    fn refresh_quick_menu_with_family(&self, family: Option<Family>) {
        let (title, status, footer, specs, focus) = self.build_quick_menu_data(family, false);
        let items: Vec<crate::QuickMenuItem> = specs
            .into_iter()
            .map(|s| crate::QuickMenuItem {
                label: s.label.into(),
                shortcut: s.shortcut.into(),
                icon_kind: s.icon_kind,
                divider_before: s.divider_before,
                danger: s.danger,
            })
            .collect();
        let model = ModelRc::new(VecModel::from(items));
        if let Some(ui) = self.ui() {
            ui.set_quick_menu_title(title.into());
            ui.set_quick_menu_status(status.into());
            ui.set_quick_menu_footer(footer.into());
            ui.set_quick_menu_items(model);
            ui.set_quick_menu_focus(focus);
        }
    }

    fn step_quick_menu(&self, delta: i32) {
        let count = self.quick_menu_actions().len() as i32;
        if count <= 0 {
            return;
        }
        let next = (self.quick_menu_focus.get() + delta).rem_euclid(count);
        self.quick_menu_focus.set(next);
        if let Some(handle) = self.external_menu.borrow_mut().as_mut() {
            handle.send(if delta < 0 { "up" } else { "down" });
        }
        if let Some(ui) = self.ui() {
            ui.set_quick_menu_focus(next);
        }
    }

    fn close_running_game(&self) {
        let is_external = matches!(
            self.running.borrow().as_ref(),
            Some(crate::play::RunningGame::External(_))
        );
        if is_external {
            self.closing_external.set(true);
        }
        if let Some(running) = self.running.borrow().as_ref() {
            running.close();
        }
    }

    pub(super) fn raise_main_window(&self) {
        let Some(ui) = self.ui() else { return };
        let want_fullscreen = self.prefs.get().console_mode || ui.window().is_fullscreen();
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            if self.re_presenting.replace(true) {
                return;
            }
            // Wayland compositors (especially GNOME Mutter) refuse to focus an already-mapped
            // background window. Destroying and re-mapping the toplevel gives RommFC a fresh
            // surface so the compositor raises and focuses it cleanly once the emulator exits.
            if want_fullscreen {
                ui.window().set_fullscreen(false);
            }
            let _ = ui.hide();
            let weak = ui.as_weak();
            Timer::single_shot(Duration::from_millis(50), move || {
                let Some(ui) = weak.upgrade() else {
                    with_controller(|c| c.re_presenting.set(false));
                    return;
                };
                let _ = ui.show();
                Timer::single_shot(Duration::from_millis(25), move || {
                    with_controller(|c| c.finish_wayland_present(want_fullscreen, 20));
                });
            });
            return;
        }
        let _ = ui.show();
        ui.window().with_winit_window(|w| {
            w.set_minimized(false);
            w.focus_window();
            w.request_redraw();
        });
        if want_fullscreen {
            ui.window().set_fullscreen(true);
        }
    }

    fn finish_wayland_present(&self, want_fullscreen: bool, retries: u8) {
        let Some(ui) = self.ui() else {
            self.re_presenting.set(false);
            return;
        };
        let mapped = ui
            .window()
            .with_winit_window(|w| {
                if want_fullscreen {
                    w.set_fullscreen(Some(
                        slint::winit_030::winit::window::Fullscreen::Borderless(None),
                    ));
                }
                w.request_redraw();
            })
            .is_some();
        if !mapped {
            if retries > 0 {
                Timer::single_shot(Duration::from_millis(25), move || {
                    with_controller(|c| c.finish_wayland_present(want_fullscreen, retries - 1));
                });
            } else {
                self.re_presenting.set(false);
            }
            return;
        }
        if want_fullscreen {
            ui.window().set_fullscreen(true);
        }
        self.re_presenting.set(false);
        // Nudge winit directly after GNOME/KWin finishes the fullscreen configure so
        // frame presentation and fullscreen state stay crisp.
        for delay_ms in [100u64, 250u64] {
            let weak = ui.as_weak();
            Timer::single_shot(Duration::from_millis(delay_ms), move || {
                if let Some(ui) = weak.upgrade() {
                    ui.window().with_winit_window(|w| {
                        if want_fullscreen && w.fullscreen().is_none() {
                            w.set_fullscreen(Some(
                                slint::winit_030::winit::window::Fullscreen::Borderless(None),
                            ));
                        }
                        w.request_redraw();
                    });
                }
            });
        }
    }

    pub(super) fn activate_quick_menu(&self, index: i32) {
        let actions = self.quick_menu_actions();
        let Some(&action) = usize::try_from(index).ok().and_then(|i| actions.get(i)) else {
            return;
        };
        match action {
            QuickAction::Resume => self.close_quick_menu(true),
            QuickAction::CloseGame => {
                let is_external = matches!(
                    self.running.borrow().as_ref(),
                    Some(crate::play::RunningGame::External(_))
                );
                self.close_quick_menu(false);
                self.close_running_game();
                if !is_external {
                    self.raise_main_window();
                }
            }
            QuickAction::Library => {
                let is_external = matches!(
                    self.running.borrow().as_ref(),
                    Some(crate::play::RunningGame::External(_))
                );
                self.close_quick_menu(false);
                if self.running.borrow().is_some() {
                    self.close_running_game();
                }
                self.back_to_library();
                if !is_external {
                    self.raise_main_window();
                }
            }
            QuickAction::Settings => {
                self.close_quick_menu(true);
                self.open_settings();
                self.raise_main_window();
            }
            QuickAction::Consoles => {
                self.close_quick_menu(true);
                self.open_console_settings("");
                self.raise_main_window();
            }
            QuickAction::ToggleConsoleMode => {
                self.close_quick_menu(true);
                self.set_console_mode(!self.prefs.get().console_mode);
                self.raise_main_window();
            }
            QuickAction::Quit => {
                self.close_quick_menu(false);
                if self.running.borrow().is_some() {
                    self.close_running_game();
                    if let Some(running) = self.running.borrow().as_ref() {
                        running.wait_exit(Duration::from_millis(800));
                    }
                }
                if self.may_quit() {
                    self.save_session();
                    let _ = slint::quit_event_loop();
                }
            }
        }
    }
}

/// LB moves to the tab on the left, which is the next one when tabs run right to left.
fn tab_step(button: u32, rtl: bool) -> i32 {
    if (button == L) != rtl {
        -1
    } else {
        1
    }
}

/// A menu on the game page the shoulder buttons step through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Menu {
    Versions,
    Files,
}

/// The game page's versions, else its files, when it has more than one.
fn shoulder_menu(ui: &crate::AppWindow) -> Option<Menu> {
    if ui.get_game_versions().row_count() > 1 {
        Some(Menu::Versions)
    } else if ui.get_game_files().row_count() > 1 {
        Some(Menu::Files)
    } else {
        None
    }
}

fn version_step(button: u32, index: i32, count: usize) -> Option<usize> {
    if count < 2 {
        return None;
    }
    let step = if button == L { -1 } else { 1 };
    Some((index + step).clamp(0, count as i32 - 1) as usize)
}

/// The buttons in a hint and what pressing them does.
pub(super) type Hint = (Vec<Badge>, &'static str);

fn guide_footer_text(family: Option<Family>, combo: &[Button]) -> String {
    let label = if combo.is_empty() {
        translate(family.map_or("Guide", |f| crate::pad_labels::name(f, Button::Mode)))
    } else {
        super::settings::short_combo_name(family.unwrap_or(Family::Xbox), combo)
    };
    format!("{label} opens this menu")
}

fn hints(
    screen: i32,
    family: Family,
    menu: Option<Menu>,
    console_mode: bool,
    needs_emulator: bool,
    menu_combo: &[Button],
) -> Vec<Hint> {
    let key = |button: Button| badge(family, button);
    let shoulders = vec![key(Button::LeftTrigger), key(Button::RightTrigger)];
    let quick_menu = if menu_combo.is_empty() {
        vec![key(Button::Mode)]
    } else {
        menu_combo.iter().copied().map(key).collect()
    };
    match screen {
        SCREEN_LIBRARY => vec![
            (
                vec![Badge::Text(gettext_noop!("D-pad"))],
                gettext_noop!("Move"),
            ),
            (vec![key(family.confirm())], gettext_noop!("Open")),
            (shoulders, gettext_noop!("Change list")),
            (vec![key(Button::West)], gettext_noop!("Surprise me")),
            (
                vec![key(Button::Select)],
                if console_mode {
                    gettext_noop!("Desktop mode")
                } else {
                    gettext_noop!("Console mode")
                },
            ),
            (quick_menu, gettext_noop!("Quick menu")),
            (vec![key(Button::Start)], gettext_noop!("Settings")),
        ],
        SCREEN_GAME => [
            Some((
                vec![Badge::Text(gettext_noop!("D-pad"))],
                gettext_noop!("Move / Scroll"),
            )),
            Some((
                vec![key(family.confirm())],
                if needs_emulator {
                    gettext_noop!("Choose emulator")
                } else {
                    gettext_noop!("Select")
                },
            )),
            Some((vec![key(Button::North)], gettext_noop!("Favorite"))),
            Some((vec![key(Button::West)], gettext_noop!("Emulator"))),
            menu.map(|menu| match menu {
                Menu::Versions => (shoulders.clone(), gettext_noop!("Change version")),
                Menu::Files => (shoulders.clone(), gettext_noop!("Change file")),
            }),
            Some((quick_menu, gettext_noop!("Quick menu"))),
            Some((vec![key(family.back())], gettext_noop!("Back"))),
        ]
        .into_iter()
        .flatten()
        .collect(),
        SCREEN_SETTINGS => vec![
            (
                vec![Badge::Text(gettext_noop!("D-pad"))],
                gettext_noop!("Move / Change"),
            ),
            (vec![key(family.confirm())], gettext_noop!("Select")),
            (shoulders, gettext_noop!("Change section")),
            (vec![key(family.back())], gettext_noop!("Back")),
        ],
        _ => Vec::new(),
    }
}

fn step_action_in_list(actions: &[i32], current: i32, delta: i32) -> Option<i32> {
    if actions.is_empty() {
        return None;
    }
    let pos = actions.iter().position(|&a| a == current).unwrap_or(0) as i32;
    let next = (pos + delta).clamp(0, actions.len() as i32 - 1) as usize;
    Some(actions[next])
}

fn rising_edge(held: &std::cell::Cell<bool>, down: bool) -> bool {
    let was_down = held.replace(down);
    down && !was_down
}

fn pad_key(badge: Badge) -> crate::PadKey {
    match badge {
        Badge::Text(text) => crate::PadKey {
            text: translate(text).into(),
            shape: "".into(),
        },
        Badge::Shape(shape) => crate::PadKey {
            text: "".into(),
            shape: shape.key().into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pad_labels::Shape;

    #[test]
    fn menu_combo_retriggers_after_release() {
        let held = std::cell::Cell::new(false);
        assert!(!rising_edge(&held, false));
        assert!(rising_edge(&held, true));
        assert!(!rising_edge(&held, true));
        assert!(!rising_edge(&held, false));
        assert!(rising_edge(&held, true));
        assert!(!rising_edge(&held, false));
        assert!(rising_edge(&held, true));
    }

    #[test]
    fn hints_name_the_buttons_of_the_controller_in_use() {
        let library = hints(SCREEN_LIBRARY, Family::Xbox, None, false, false, &[]);
        assert_eq!(library[1], (vec![Badge::Text("A")], "Open"));
        assert_eq!(
            library[2],
            (vec![Badge::Text("LB"), Badge::Text("RB")], "Change list")
        );
        assert_eq!(library[3], (vec![Badge::Text("X")], "Surprise me"));
        assert_eq!(library[4].1, "Console mode");
        assert_eq!(library[5], (vec![Badge::Text("Xbox")], "Quick menu"));
        let custom = hints(
            SCREEN_LIBRARY,
            Family::Xbox,
            None,
            true,
            false,
            &[Button::LeftThumb, Button::RightThumb],
        );
        assert_eq!(
            custom[5],
            (vec![Badge::Text("LS"), Badge::Text("RS")], "Quick menu")
        );
        assert_eq!(
            guide_footer_text(Some(Family::Xbox), &[Button::LeftThumb, Button::RightThumb]),
            "LS + RS opens this menu"
        );
        assert_eq!(
            guide_footer_text(Some(Family::Ps5), &[Button::LeftThumb, Button::RightThumb]),
            "L3 + R3 opens this menu"
        );
        let console_library = hints(SCREEN_LIBRARY, Family::Xbox, None, true, false, &[]);
        assert_eq!(console_library[4].1, "Desktop mode");
        let game = hints(SCREEN_GAME, Family::Ps5, None, false, false, &[]);
        assert_eq!(game[0], (vec![Badge::Text("D-pad")], "Move / Scroll"));
        assert_eq!(game[1], (vec![Badge::Shape(Shape::Cross)], "Select"));
        assert_eq!(game[4].1, "Quick menu");
        assert_eq!(game[5], (vec![Badge::Shape(Shape::Circle)], "Back"));
        assert_eq!(game.len(), 6);
        let unconfigured = hints(SCREEN_GAME, Family::Xbox, None, false, true, &[]);
        assert_eq!(unconfigured[1].1, "Choose emulator");
        let versioned = hints(
            SCREEN_GAME,
            Family::Xbox,
            Some(Menu::Versions),
            false,
            false,
            &[],
        );
        assert_eq!(
            versioned[4],
            (vec![Badge::Text("LB"), Badge::Text("RB")], "Change version")
        );
        assert_eq!(versioned[6], (vec![Badge::Text("B")], "Back"));
        let files = hints(
            SCREEN_GAME,
            Family::Xbox,
            Some(Menu::Files),
            false,
            false,
            &[],
        );
        assert_eq!(files[4].1, "Change file");
        let settings = hints(SCREEN_SETTINGS, Family::Nintendo, None, false, false, &[]);
        assert_eq!(settings[3], (vec![Badge::Text("B")], "Back"));
    }

    #[test]
    fn game_action_cursor_steps_within_available_actions() {
        let actions = [
            GAME_ACTION_PRIMARY,
            GAME_ACTION_EMULATOR,
            GAME_ACTION_DELETE,
            GAME_ACTION_FAVORITE,
        ];
        assert_eq!(
            step_action_in_list(&actions, GAME_ACTION_PRIMARY, 1),
            Some(GAME_ACTION_EMULATOR)
        );
        assert_eq!(
            step_action_in_list(&actions, GAME_ACTION_PRIMARY, -1),
            Some(GAME_ACTION_PRIMARY)
        );
        assert_eq!(
            step_action_in_list(&actions, GAME_ACTION_FAVORITE, 1),
            Some(GAME_ACTION_FAVORITE)
        );
        // Skipping unavailable actions (e.g. Delete hidden when not downloaded)
        let without_delete = [
            GAME_ACTION_PRIMARY,
            GAME_ACTION_EMULATOR,
            GAME_ACTION_FAVORITE,
        ];
        assert_eq!(
            step_action_in_list(&without_delete, GAME_ACTION_EMULATOR, 1),
            Some(GAME_ACTION_FAVORITE)
        );
        assert_eq!(step_action_in_list(&[], 0, 1), None);
    }

    #[test]
    fn shoulder_buttons_step_through_versions_and_stop_at_the_ends() {
        assert_eq!(version_step(L, 1, 3), Some(0));
        assert_eq!(version_step(R, 1, 3), Some(2));
        assert_eq!(version_step(L, 0, 3), Some(0));
        assert_eq!(version_step(R, 2, 3), Some(2));
        assert_eq!(version_step(R, 0, 1), None);
        assert_eq!(version_step(R, 0, 0), None);
    }

    #[test]
    fn shoulder_buttons_move_through_tabs_the_way_they_run() {
        assert_eq!(tab_step(L, false), -1);
        assert_eq!(tab_step(R, false), 1);
        assert_eq!(tab_step(L, true), 1);
        assert_eq!(tab_step(R, true), -1);
    }
}
