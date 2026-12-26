//! Portal Akademik: snapshot native (bila terverifikasi), Mode Web via
//! browser default (nol WebView2), peringatan HTTP jujur, impor selektor.

use egui::RichText;
use unimal_model::{PortalKind, PortalTransportStatus, ScheduleDay};

use crate::state::app_state::{App, HttpAction, PortalTab};
use crate::state::bridge;
use crate::state::format;
use crate::state::i18n::StrKey;
use crate::ui::shell::request_http_gate;

const PORTAL_URL: &str = "https://portal.unimal.ac.id";
const DAY_ORDER: [ScheduleDay; 7] = [
    ScheduleDay::Senin,
    ScheduleDay::Selasa,
    ScheduleDay::Rabu,
    ScheduleDay::Kamis,
    ScheduleDay::Jumat,
    ScheduleDay::Sabtu,
    ScheduleDay::Minggu,
];

fn tab_key(tab: PortalTab) -> StrKey {
    match tab {
        PortalTab::Schedule => StrKey::PortalSchedule,
        PortalTab::Krs => StrKey::PortalKrs,
        PortalTab::Khs => StrKey::PortalKhs,
        PortalTab::Transcript => StrKey::PortalTranscript,
        PortalTab::Web => StrKey::PortalWeb,
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    ui.heading(app.t(StrKey::NavPortal));
    ui.add_space(4.0);

    // --- Banner transport ---
    let insecure_http = matches!(
        app.probe_result,
        Some(Ok(PortalTransportStatus::HttpOnlyAvailable { .. }))
    ) || app
        .engine_settings
        .as_ref()
        .map(|s| s.portal_allow_insecure_http)
        .unwrap_or(false);
    if insecure_http {
        ui.label(
            RichText::new(format!(
                "⚠ {}",
                app.t(StrKey::HttpWarningShort)
            ))
            .color(egui::Color32::from_rgb(0xFF, 0xC1, 0x66))
            .strong(),
        );
    }

    // --- Tab ---
    ui.horizontal(|ui| {
        for tab in [
            PortalTab::Schedule,
            PortalTab::Krs,
            PortalTab::Khs,
            PortalTab::Transcript,
            PortalTab::Web,
        ] {
            if ui.selectable_label(app.portal_tab == tab, app.t(tab_key(tab))).clicked() {
                app.portal_tab = tab;
            }
        }
    });
    ui.separator();

    match app.portal_tab {
        PortalTab::Schedule => show_schedule(app, ui),
        PortalTab::Krs => show_krs(app, ui),
        PortalTab::Khs => show_khs(app, ui),
        PortalTab::Transcript => show_transcript(app, ui),
        PortalTab::Web => show_web(app, ui),
    }

    ui.separator();
    show_status_card(app, ui);
}

fn show_schedule(app: &mut App, ui: &mut egui::Ui) {
    let entries = bridge::schedules_from_snapshots(&app.snapshots);
    if entries.is_empty() {
        ui.label(app.t(StrKey::PortalNoData));
        ui.label(app.t(StrKey::PortalUnverifiedCard));
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("portal-schedule")
        .show(ui, |ui| {
            for day in DAY_ORDER {
                let day_entries: Vec<_> = entries.iter().filter(|e| e.day == day).collect();
                if day_entries.is_empty() {
                    continue;
                }
                ui.label(RichText::new(day.as_str()).strong());
                for entry in day_entries {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}–{}",
                                format::format_minutes(entry.start_minute),
                                format::format_minutes(entry.end_minute)
                            ))
                            .monospace(),
                        );
                        ui.label(&entry.course_name);
                        if let Some(room) = &entry.room {
                            ui.label(room);
                        }
                        if let Some(lecturer) = &entry.lecturer {
                            ui.label(lecturer);
                        }
                    });
                }
            }
            if !app.schedule_conflicts.is_empty() {
                ui.separator();
                ui.label(RichText::new(app.t(StrKey::PortalConflicts)).strong());
                for conflict in &app.schedule_conflicts {
                    ui.label(format!(
                        "{}: {} ↔ {}",
                        conflict.day.as_str(),
                        conflict.first_course,
                        conflict.second_course
                    ));
                }
            }
        });
}

fn show_krs(app: &mut App, ui: &mut egui::Ui) {
    let Some(courses) = bridge::krs_from_snapshots(&app.snapshots) else {
        ui.label(app.t(StrKey::PortalNoData));
        ui.label(app.t(StrKey::PortalUnverifiedCard));
        return;
    };
    let total: i64 = courses.iter().map(|c| c.sks).sum();
    egui::ScrollArea::vertical()
        .id_salt("portal-krs")
        .show(ui, |ui| {
            for course in &courses {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&course.code).monospace());
                    ui.label(&course.name);
                    ui.label(RichText::new(course.sks.to_string()).monospace());
                    if let Some(class) = &course.class_label {
                        ui.label(class);
                    }
                    if let Some(status) = &course.status {
                        ui.label(status);
                    }
                });
            }
            ui.separator();
            ui.label(
                RichText::new(format!(
                    "{}: {} {}",
                    app.t(StrKey::TotalSks),
                    format::group_int(total, app.ui.lang),
                    app.t(StrKey::Sks)
                ))
                .monospace()
                .strong(),
            );
        });
}

fn show_khs(app: &mut App, ui: &mut egui::Ui) {
    let Some((courses, ips)) = bridge::khs_from_snapshots(&app.snapshots) else {
        ui.label(app.t(StrKey::PortalNoData));
        ui.label(app.t(StrKey::PortalUnverifiedCard));
        show_grade_events(app, ui);
        return;
    };
    egui::ScrollArea::vertical()
        .id_salt("portal-khs")
        .show(ui, |ui| {
            for course in &courses {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&course.code).monospace());
                    ui.label(format!("{} · {}", course.name, course.grade_letter));
                    ui.label(RichText::new(course.sks.to_string()).monospace());
                });
            }
            if let Some(ips) = ips {
                ui.label(
                    RichText::new(format!("IPS: {}", format::format_gpa(ips, app.ui.lang)))
                        .monospace()
                        .strong(),
                );
            }
        });
    show_grade_events(app, ui);
}

fn show_grade_events(app: &mut App, ui: &mut egui::Ui) {
    if app.grade_events.is_empty() {
        return;
    }
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(RichText::new(app.t(StrKey::PortalGradeEvents)).strong());
        if ui.button(app.t(StrKey::MarkRead)).clicked() {
            if let Some(engine) = app.engine.clone() {
                match engine.mark_grade_events_read() {
                    Ok(_) => app.refresh_all(),
                    Err(err) => {
                        let code = err.code().to_owned();
                        app.error_message = Some(app.err_text(&code));
                    }
                }
            }
        }
    });
    for event in &app.grade_events {
        let marker = if event.is_read { "•" } else { "●" };
        ui.label(format!(
            "{marker} {} — {} ({}) {} → {}",
            event.semester_label,
            event.course_name,
            event.course_code,
            event.old_grade.as_deref().unwrap_or("—"),
            event.new_grade
        ));
    }
}

fn show_transcript(app: &mut App, ui: &mut egui::Ui) {
    let snapshot = app
        .snapshots
        .iter()
        .find(|s| s.kind == PortalKind::Transcript);
    let courses: Option<Vec<unimal_model::KhsCourse>> = snapshot.and_then(|snap| {
        serde_json::from_str::<Vec<unimal_model::KhsCourse>>(&snap.payload_json).ok()
    });
    let Some(courses) = courses else {
        ui.label(app.t(StrKey::PortalNoData));
        ui.label(app.t(StrKey::PortalUnverifiedCard));
        return;
    };
    egui::ScrollArea::vertical()
        .id_salt("portal-transcript")
        .show(ui, |ui| {
            for course in &courses {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&course.code).monospace());
                    ui.label(format!("{} · {}", course.name, course.grade_letter));
                    ui.label(RichText::new(course.sks.to_string()).monospace());
                });
            }
        });
}

fn show_web(app: &mut App, ui: &mut egui::Ui) {
    if app.selector_status == unimal_model::SelectorProfileStatus::UnverifiedDefault {
        ui.label(app.t(StrKey::PortalUnverifiedCard));
        ui.add_space(4.0);
    }
    if ui.button(app.t(StrKey::PortalOpenWeb)).clicked() {
        open_portal_gated(app);
    }
    if ui.button(app.t(StrKey::PortalOpenBrowser)).clicked() {
        open_portal_gated(app);
    }
    ui.add_space(8.0);

    // --- Login native ---
    ui.label(RichText::new(app.t(StrKey::PortalLogin)).strong());
    ui.horizontal(|ui| {
        ui.label(app.t(StrKey::Username));
        ui.add(egui::TextEdit::singleline(&mut app.portal_username).desired_width(220.0));
    });
    ui.horizontal(|ui| {
        ui.label(app.t(StrKey::Password));
        ui.add(
            egui::TextEdit::singleline(&mut app.portal_password)
                .password(true)
                .desired_width(220.0),
        );
    });
    let remember_label = app.t(StrKey::RememberCredentials);
    ui.checkbox(&mut app.remember_credentials, remember_label);
    ui.horizontal(|ui| {
        if ui.button(app.t(StrKey::PortalSyncLogin)).clicked() {
            login_gated(app);
        }
        if ui.button(app.t(StrKey::PortalLogout)).clicked() {
            if let Some(engine) = app.engine.clone() {
                match engine.portal_logout() {
                    Ok(()) => {
                        app.status_message = Some(app.t(StrKey::Saved).to_owned());
                    }
                    Err(err) => app.error_message = Some(app.err_text(err.code())),
                }
            }
        }
        if app.login_pending {
            ui.label(app.t(StrKey::Loading));
        }
    });
    if app.selector_status == unimal_model::SelectorProfileStatus::UnverifiedDefault {
        ui.label(
            RichText::new(app.err_text("E_SELECTORS_NOT_VERIFIED")).weak(),
        );
    }
    if app.has_saved_credentials
        && ui.button(app.t(StrKey::DeleteCredentials)).clicked()
    {
        app.delete_credentials();
        app.status_message = Some(app.t(StrKey::Saved).to_owned());
    }
    ui.add_space(8.0);

    // --- Impor profil & uji parse lokal ---
    ui.horizontal(|ui| {
        if ui.button(app.t(StrKey::PortalImportProfile)).clicked() {
            import_profile(app);
        }
    });
    if let Some(result) = &app.portal_import_result {
        ui.label(result);
    }
    ui.label(RichText::new(app.t(StrKey::PortalTestParse)).strong());
    ui.add(
        egui::TextEdit::multiline(&mut app.test_html)
            .desired_rows(4)
            .desired_width(f32::INFINITY),
    );
    ui.horizontal(|ui| {
        let kinds = ["schedule", "krs", "khs"];
        egui::ComboBox::from_label("kind")
            .selected_text(kinds[app.test_kind_index.min(2)])
            .show_ui(ui, |ui| {
                for (idx, kind) in kinds.iter().enumerate() {
                    ui.selectable_value(&mut app.test_kind_index, idx, *kind);
                }
            });
        if ui.button(app.t(StrKey::PortalTestParse)).clicked() {
            test_parse(app);
        }
    });
    if let Some(result) = &app.test_result {
        ui.label(RichText::new(result).monospace());
    }
}

fn open_portal_gated(app: &mut App) {
    let https = matches!(
        app.probe_result,
        Some(Ok(PortalTransportStatus::HttpsAvailable))
    );
    if https || app.http_acknowledged {
        app.open_url(PORTAL_URL);
    } else {
        request_http_gate(app, HttpAction::OpenPortalWeb);
    }
}

fn login_gated(app: &mut App) {
    let http_only = matches!(
        app.probe_result,
        Some(Ok(PortalTransportStatus::HttpOnlyAvailable { .. }))
    );
    let allowed = app
        .engine_settings
        .as_ref()
        .map(|s| s.portal_allow_insecure_http)
        .unwrap_or(false);
    if http_only && allowed && !app.http_acknowledged {
        request_http_gate(app, HttpAction::Login);
    } else {
        app.start_login_now();
    }
}

fn import_profile(app: &mut App) {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("TOML", &["toml"])
        .pick_file()
    else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        app.portal_import_result = Some(app.err_text("E_INVALID_INPUT"));
        return;
    };
    let Some(engine) = app.engine.clone() else {
        return;
    };
    match engine.import_portal_selector_profile(&text) {
        Ok(status) => {
            app.selector_status = status;
            app.portal_import_result = Some(format!("{status:?}"));
            app.refresh_all();
        }
        Err(err) => {
            let code = err.code().to_owned();
            app.portal_import_result = Some(app.err_text(&code));
        }
    }
}

fn test_parse(app: &mut App) {
    let kind = match app.test_kind_index {
        1 => PortalKind::Krs,
        2 => PortalKind::Khs,
        _ => PortalKind::Schedule,
    };
    let Some(engine) = app.engine.clone() else {
        return;
    };
    app.test_result = Some(match engine.test_parse_portal_html(kind, &app.test_html) {
        Ok(summary) => summary,
        Err(err) => app.err_text(err.code()),
    });
}

fn show_status_card(app: &mut App, ui: &mut egui::Ui) {
    ui.label(RichText::new(app.t(StrKey::PortalSelectorStatus)).strong());
    let selector_text = match app.selector_status {
        unimal_model::SelectorProfileStatus::Verified => app.t(StrKey::SelectorVerified),
        unimal_model::SelectorProfileStatus::UserImported => app.t(StrKey::SelectorImported),
        unimal_model::SelectorProfileStatus::UnverifiedDefault => {
            app.t(StrKey::SelectorUnverified)
        }
    };
    ui.label(selector_text);

    // Probe transport
    ui.horizontal(|ui| {
        if ui.button(app.t(StrKey::PortalProbe)).clicked() {
            app.probe_pending = true;
            if let Some(engine) = app.engine.clone() {
                bridge::spawn_probe(engine, app.async_tx.clone());
            }
        }
        if app.probe_pending {
            ui.label(app.t(StrKey::Loading));
        }
        match &app.probe_result {
            Some(Ok(status)) => {
                let text = match status {
                    PortalTransportStatus::HttpsAvailable => app.t(StrKey::TransportHttps),
                    PortalTransportStatus::HttpOnlyAvailable { .. } => {
                        app.t(StrKey::TransportHttp)
                    }
                    PortalTransportStatus::Unreachable => app.t(StrKey::TransportUnreachable),
                };
                ui.label(text);
            }
            Some(Err(code)) => {
                ui.label(RichText::new(app.err_text(code)).color(egui::Color32::from_rgb(0xBA, 0x1A, 0x1A)));
            }
            None => {}
        }
    });

    // Toggle izinkan HTTP (dengan gerbang peringatan saat mengaktifkan)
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

    // Snapshot tersimpan
    ui.label(RichText::new(app.t(StrKey::PortalSnapshots)).strong());
    if app.snapshots.is_empty() {
        ui.label(app.t(StrKey::PortalNoData));
    }
    for snapshot in &app.snapshots {
        let source_key = if snapshot.source_is_https {
            StrKey::SourceHttps
        } else {
            StrKey::SourceHttp
        };
        ui.label(format!(
            "{:?} • {} • {} • {}",
            snapshot.kind,
            format::format_epoch_ms(snapshot.fetched_at_ms),
            app.t(source_key),
            snapshot.parser_mode
        ));
    }

    if ui.button(app.t(StrKey::PortalPurge)).clicked() {
        app.purge_confirm = true;
    }
}
