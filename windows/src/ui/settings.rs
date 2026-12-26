//! Pengaturan: tema, bahasa, portable, engine (RAMA/HTTP), kredensial,
//! diagnostik, dan tentang.

use egui::RichText;

use crate::state::app_state::{App, HttpAction};
use crate::state::i18n::{Lang, StrKey};
use crate::theme::palette::ThemeMode;
use crate::ui::shell::request_http_gate;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    ui.heading(app.t(StrKey::NavSettings));
    egui::ScrollArea::vertical()
        .id_salt("settings-scroll")
        .show(ui, |ui| {
            // Tema
            ui.label(RichText::new(app.t(StrKey::Theme)).strong());
            ui.horizontal(|ui| {
                let modes = [
                    (ThemeMode::System, StrKey::ThemeSystem),
                    (ThemeMode::Light, StrKey::ThemeLight),
                    (ThemeMode::Dark, StrKey::ThemeDark),
                    (ThemeMode::Amoled, StrKey::ThemeAmoled),
                ];
                for (mode, key) in modes {
                    if ui.selectable_label(app.ui.theme == mode, app.t(key)).clicked() {
                        app.ui.theme = mode;
                        app.apply_theme(ui.ctx());
                        app.save_ui_settings();
                    }
                }
            });

            // Bahasa
            ui.label(RichText::new(app.t(StrKey::Language)).strong());
            ui.horizontal(|ui| {
                for lang in [Lang::Id, Lang::En] {
                    if ui
                        .selectable_label(app.ui.lang == lang, lang.label())
                        .clicked()
                    {
                        app.ui.lang = lang;
                        app.save_ui_settings();
                    }
                }
            });

            // Portable
            ui.separator();
            let portable_text = if app.paths.portable {
                app.t(StrKey::PortableOn)
            } else {
                app.t(StrKey::PortableOff)
            };
            ui.label(portable_text);
            ui.label(format!(
                "{}: {}",
                app.t(StrKey::DataDir),
                app.paths.data_dir.display()
            ));

            // Engine: RAMA
            ui.separator();
            ui.label(RichText::new("RAMA").strong());
            ui.horizontal(|ui| {
                ui.label(app.t(StrKey::SettingsDelay));
                ui.add(egui::TextEdit::singleline(&mut app.delay_text).desired_width(90.0));
            });
            let published_label = app.t(StrKey::SettingsPublishedOnly);
            ui.checkbox(&mut app.published_only_setting, published_label);
            ui.horizontal(|ui| {
                ui.label(app.t(StrKey::SettingsReminder));
                ui.add(egui::TextEdit::singleline(&mut app.reminder_text).desired_width(70.0));
            });
            if ui.button(app.t(StrKey::Apply)).clicked() {
                apply_engine_settings(app);
            }

            // Engine: HTTP Portal
            ui.separator();
            let allow_http = app
                .engine_settings
                .as_ref()
                .map(|s| s.portal_allow_insecure_http)
                .unwrap_or(false);
            let mut allow_value = allow_http;
            if ui
                .checkbox(&mut allow_value, app.t(StrKey::PortalAllowHttp))
                .changed()
            {
                if allow_value && !app.http_acknowledged {
                    request_http_gate(app, HttpAction::SetAllowHttp(true));
                } else {
                    app.set_allow_http_now(allow_value);
                }
            }
            if ui.button(app.t(StrKey::DeleteCredentials)).clicked() {
                app.delete_credentials();
                app.status_message = Some(app.t(StrKey::Saved).to_owned());
            }

            // Diagnostik
            ui.separator();
            ui.label(RichText::new(app.t(StrKey::Diagnostics)).strong());
            for item in &app.self_check {
                let mark = if item.ok { "✓" } else { "✗" };
                ui.label(format!("{} {} — {}", mark, item.name, item.detail));
            }
            if let Some(cache) = &app.cache {
                ui.label(
                    RichText::new(format!(
                        "{}: {}",
                        app.t(StrKey::CacheBreakdown),
                        crate::state::format::format_bytes(cache.total_bytes, app.ui.lang)
                    ))
                    .monospace(),
                );
            }

            // Tentang
            ui.separator();
            ui.label(RichText::new(app.t(StrKey::SettingsAbout)).strong());
            ui.label(app.t(StrKey::SettingsAboutBody));
            ui.label(app.t(StrKey::Unofficial));
        });
}

fn apply_engine_settings(app: &mut App) {
    let Some(engine) = app.engine.clone() else {
        return;
    };
    let mut apply = |key: &str, json: String| -> Result<(), String> {
        engine
            .update_setting(key, &json)
            .map(|settings| {
                app.engine_settings = Some(settings);
            })
            .map_err(|err| err.code().to_owned())
    };
    let mut failed: Option<String> = None;
    if let Ok(delay) = app.delay_text.trim().parse::<u32>() {
        if let Err(code) = apply("rama_delay_ms", delay.to_string()) {
            failed = Some(code);
        }
    } else {
        failed = Some("E_INVALID_INPUT".to_owned());
    }
    if failed.is_none() {
        let json = if app.published_only_setting {
            "true"
        } else {
            "false"
        };
        if let Err(code) = apply("rama_default_published_only", json.to_owned()) {
            failed = Some(code);
        }
    }
    if failed.is_none() {
        if let Ok(reminder) = app.reminder_text.trim().parse::<u32>() {
            if let Err(code) = apply("class_reminder_minutes_before", reminder.to_string()) {
                failed = Some(code);
            }
        } else {
            failed = Some("E_INVALID_INPUT".to_owned());
        }
    }
    match failed {
        Some(code) => app.error_message = Some(app.err_text(&code)),
        None => {
            app.status_message = Some(app.t(StrKey::Saved).to_owned());
            app.refresh_all();
        }
    }
}
