//! Shell utama: panel atas, sidebar navigasi, dialog HTTP/purge,
//! shortcut keyboard, dan perilaku tutup-ke-tray.

use egui::{Align2, Vec2};

use crate::state::app_state::{App, HttpAction, Page};
use crate::state::i18n::StrKey;

use super::{home, logs, portal, rama, settings, tools};

/// Aksi pintasan keyboard (Ctrl+...).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    SearchRama,
    SyncNow,
    ExportSelected,
    ToggleBookmark,
    OpenSettings,
    CloseDialog,
}

/// Memetakan tombol ke pintasan (fungsi murni, dapat dites).
pub fn shortcut_action(ctrl: bool, key: egui::Key) -> Option<Shortcut> {
    if !ctrl {
        return None;
    }
    match key {
        egui::Key::F => Some(Shortcut::SearchRama),
        egui::Key::R => Some(Shortcut::SyncNow),
        egui::Key::E => Some(Shortcut::ExportSelected),
        egui::Key::B => Some(Shortcut::ToggleBookmark),
        egui::Key::Comma => Some(Shortcut::OpenSettings),
        _ => None,
    }
}

/// Gambar seluruh jendela (dipanggil eframe `App::update`).
pub fn show(app: &mut App, ctx: &egui::Context) {
    app.poll_background();

    // --- Pintasan keyboard ---
    let (ctrl_f, ctrl_r, ctrl_e, ctrl_b, ctrl_comma, escape) = ctx.input(|i| {
        (
            i.modifiers.ctrl && i.key_pressed(egui::Key::F),
            i.modifiers.ctrl && i.key_pressed(egui::Key::R),
            i.modifiers.ctrl && i.key_pressed(egui::Key::E),
            i.modifiers.ctrl && i.key_pressed(egui::Key::B),
            i.modifiers.ctrl && i.key_pressed(egui::Key::Comma),
            i.key_pressed(egui::Key::Escape),
        )
    });
    if escape {
        app.http_action = None;
        app.purge_confirm = false;
        app.allow_http_confirm = false;
    }
    if ctrl_f {
        app.page = Page::Rama;
    }
    if let Some(action) = [
        (ctrl_r, egui::Key::R),
        (ctrl_e, egui::Key::E),
        (ctrl_b, egui::Key::B),
        (ctrl_comma, egui::Key::Comma),
    ]
    .iter()
    .filter_map(|(pressed, key)| {
        if *pressed {
            shortcut_action(true, *key)
        } else {
            None
        }
    })
    .next()
    {
        match action {
            Shortcut::SyncNow => {
                let mode = sync_mode_from_index(app.sync_mode_index);
                app.start_sync(mode);
            }
            Shortcut::ExportSelected => {
                rama::export_selected(app, unimal_model::ExportFormat::Ris);
            }
            Shortcut::ToggleBookmark => app.toggle_selected_bookmark(),
            Shortcut::OpenSettings => app.page = Page::Settings,
            _ => {}
        }
    }

    // --- Tray: tampilkan jendela bila diminta ---
    if app.tray_restore_pending {
        app.tray_restore_pending = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    // --- Tutup jendela: sembunyikan ke tray bila tray aktif ---
    let close_requested = ctx.input(|i| i.viewport().close_requested());
    if close_requested {
        if app.tray_exit_requested() {
            app.shutdown_all();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if app.tray_available() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        } else {
            app.shutdown_all();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    // --- Panel atas ---
    egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.heading(app.t(StrKey::AppTitle));
            ui.label(app.t(StrKey::Unofficial));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let portable = if app.paths.portable {
                    app.t(StrKey::PortableOn)
                } else {
                    app.t(StrKey::PortableOff)
                };
                ui.label(portable);
                if let Ok(state) = app.sync_ui.lock() {
                    if state.running {
                        ui.spinner();
                        ui.label(format!(
                            "{} {} • {} {}",
                            state.pages,
                            app.t(StrKey::SyncPages),
                            state.records,
                            app.t(StrKey::SyncRecords)
                        ));
                        if let Some(mode) = state.mode {
                            let mode_text = match mode {
                                unimal_model::SyncMode::QuickRecent => app.t(StrKey::ModeQuick),
                                unimal_model::SyncMode::Incremental => app.t(StrKey::ModeIncremental),
                                unimal_model::SyncMode::Full => app.t(StrKey::ModeFull),
                            };
                            ui.label(mode_text);
                        }
                    }
                }
            });
        });
        if let Some(message) = app.status_message.clone() {
            if message != "exit" {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(message.clone()).strong());
                    if ui.button("×").clicked() {
                        app.status_message = None;
                    }
                });
            }
        }
        if let Some(error) = app.error_message.clone() {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(error.clone())
                        .color(egui::Color32::from_rgb(0xBA, 0x1A, 0x1A)),
                );
                if ui.button("×").clicked() {
                    app.error_message = None;
                }
            });
        }
    });

    // --- Sidebar navigasi ---
    egui::SidePanel::left("nav")
        .default_width(190.0)
        .show(ctx, |ui| {
            let pages = [
                (Page::Home, StrKey::NavHome),
                (Page::Rama, StrKey::NavRama),
                (Page::Portal, StrKey::NavPortal),
                (Page::Tools, StrKey::NavTools),
                (Page::Settings, StrKey::NavSettings),
                (Page::Logs, StrKey::NavLogs),
            ];
            for (page, key) in pages {
                if ui.selectable_label(app.page == page, app.t(key)).clicked() {
                    app.page = page;
                }
            }
            ui.separator();
            ui.label(
                egui::RichText::new(app.t(StrKey::ShortcutsHint)).small().weak(),
            );
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.label(
                    egui::RichText::new(app.t(StrKey::Unofficial))
                        .small()
                        .weak(),
                );
            });
        });

    // --- Konten tengah ---
    egui::CentralPanel::default().show(ctx, |ui| {
        if app.engine.is_none() {
            ui.vertical_centered(|ui| {
                ui.add_space(60.0);
                ui.label(app.t(StrKey::EngineInitError));
                if let Some(code) = &app.init_error {
                    ui.label(egui::RichText::new(code.clone()).monospace());
                }
                if ui.button(app.t(StrKey::Close)).clicked() {
                    app.shutdown_all();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            return;
        }
        match app.page {
            Page::Home => home::show(app, ui),
            Page::Rama => rama::show(app, ui),
            Page::Portal => portal::show(app, ui),
            Page::Tools => tools::show(app, ui),
            Page::Settings => settings::show(app, ui),
            Page::Logs => logs::show(app, ui),
        }
    });

    show_http_dialog(app, ctx);
    show_purge_dialog(app, ctx);
}

fn sync_mode_from_index(index: usize) -> unimal_model::SyncMode {
    match index {
        0 => unimal_model::SyncMode::QuickRecent,
        2 => unimal_model::SyncMode::Full,
        _ => unimal_model::SyncMode::Incremental,
    }
}

fn show_http_dialog(app: &mut App, ctx: &egui::Context) {
    if app.http_action.is_none() {
        return;
    }
    let mut acknowledge = false;
    let mut cancel = false;
    egui::Window::new(app.t(StrKey::PortalHttpTitle).to_owned())
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.set_max_width(460.0);
            ui.label(egui::RichText::new(app.t(StrKey::HttpWarningShort)).strong());
            ui.label(app.t(StrKey::PortalHttpBody));
            ui.horizontal(|ui| {
                if ui.button(app.t(StrKey::PortalHttpAck)).clicked() {
                    acknowledge = true;
                }
                if ui.button(app.t(StrKey::Cancel)).clicked() {
                    cancel = true;
                }
            });
        });
    if acknowledge {
        app.http_acknowledged = true;
        if let Some(action) = app.http_action.take() {
            app.execute_http_action(action);
        }
    } else if cancel {
        app.http_action = None;
    }
}

fn show_purge_dialog(app: &mut App, ctx: &egui::Context) {
    if !app.purge_confirm {
        return;
    }
    let mut confirm = false;
    let mut cancel = false;
    egui::Window::new(app.t(StrKey::PortalPurge).to_owned())
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.set_max_width(420.0);
            ui.label(app.t(StrKey::PortalPurgeConfirm));
            ui.horizontal(|ui| {
                if ui.button(app.t(StrKey::Confirm)).clicked() {
                    confirm = true;
                }
                if ui.button(app.t(StrKey::Cancel)).clicked() {
                    cancel = true;
                }
            });
        });
    if confirm {
        app.purge_confirm = false;
        if let Some(engine) = app.engine.clone() {
            match engine.purge_portal_data() {
                Ok(_) => app.refresh_all(),
                Err(err) => {
                    let code = err.code().to_owned();
                    app.error_message = Some(app.err_text(&code));
                }
            }
        }
    } else if cancel {
        app.purge_confirm = false;
    }
}

/// Menghormati `HttpAction` yang mungkin dipakai layar lain.
pub fn request_http_gate(app: &mut App, action: HttpAction) {
    app.http_action = Some(action);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_map_complete() {
        assert_eq!(
            shortcut_action(true, egui::Key::F),
            Some(Shortcut::SearchRama)
        );
        assert_eq!(
            shortcut_action(true, egui::Key::R),
            Some(Shortcut::SyncNow)
        );
        assert_eq!(
            shortcut_action(true, egui::Key::E),
            Some(Shortcut::ExportSelected)
        );
        assert_eq!(
            shortcut_action(true, egui::Key::B),
            Some(Shortcut::ToggleBookmark)
        );
        assert_eq!(
            shortcut_action(true, egui::Key::Comma),
            Some(Shortcut::OpenSettings)
        );
        assert_eq!(shortcut_action(false, egui::Key::F), None);
        assert_eq!(shortcut_action(true, egui::Key::A), None);
    }
}
