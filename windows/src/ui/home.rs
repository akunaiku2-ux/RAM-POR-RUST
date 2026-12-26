//! Beranda: kelas berikutnya, IPK simulasi terakhir, arsip RAMA,
//! status Portal, perubahan nilai, pintasan direktori kampus.

use egui::RichText;

use crate::state::app_state::{App, Page};
use crate::state::bridge;
use crate::state::format;
use crate::state::i18n::StrKey;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    ui.heading(app.t(StrKey::NavHome));
    ui.label(app.t(StrKey::Unofficial));
    ui.add_space(8.0);

    if ui.button(app.t(StrKey::Refresh)).clicked() {
        app.refresh_all();
    }
    ui.add_space(8.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        // --- Kelas berikutnya ---
        egui::CollapsingHeader::new(app.t(StrKey::HomeNextClass))
            .default_open(true)
            .show(ui, |ui| {
                let entries = bridge::schedules_from_snapshots(&app.snapshots);
                let Some(engine) = app.engine.clone() else {
                    return;
                };
                if entries.is_empty() {
                    ui.label(app.t(StrKey::HomeNoClass));
                    return;
                }
                let next = engine.get_next_class_wib(&entries, engine.now_ms());
                let render_entry = |ui: &mut egui::Ui, entry: &unimal_model::ScheduleEntry| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {}–{}",
                                entry.day.as_str(),
                                format::format_minutes(entry.start_minute),
                                format::format_minutes(entry.end_minute)
                            ))
                            .monospace()
                            .strong(),
                        );
                        ui.label(&entry.course_name);
                        if let Some(room) = &entry.room {
                            ui.label(room);
                        }
                    });
                    if let Some(lecturer) = &entry.lecturer {
                        ui.label(lecturer);
                    }
                };
                if let Some(ongoing) = &next.ongoing {
                    render_entry(ui, ongoing);
                } else if let Some(upcoming) = &next.next {
                    render_entry(ui, upcoming);
                } else {
                    ui.label(app.t(StrKey::HomeNoClass));
                }
                if !app.schedule_conflicts.is_empty() {
                    ui.label(
                        RichText::new(format!(
                            "{}: {}",
                            app.t(StrKey::PortalConflicts),
                            app.schedule_conflicts.len()
                        ))
                        .color(egui::Color32::from_rgb(0xBA, 0x1A, 0x1A)),
                    );
                }
            });

        // --- IPK sementara (simulasi terakhir) ---
        egui::CollapsingHeader::new(app.t(StrKey::HomeTentativeGpa))
            .default_open(true)
            .show(ui, |ui| {
                match &app.gpa_result {
                    Some(result) => {
                        ui.label(
                            RichText::new(format::format_gpa(result.ipk, app.ui.lang))
                                .monospace()
                                .heading(),
                        );
                        ui.label(format!(
                            "{} {} {}",
                            format::group_int(result.total_sks, app.ui.lang),
                            app.t(StrKey::Sks),
                            app.t(StrKey::GpaSimulatorNote)
                        ));
                    }
                    None => {
                        ui.label(egui::RichText::new("—").monospace());
                        ui.label(app.t(StrKey::GpaSimulatorNote));
                        if ui.button(app.t(StrKey::ToolsGpaTitle)).clicked() {
                            app.page = Page::Tools;
                        }
                    }
                }
            });

        // --- Arsip RAMA ---
        egui::CollapsingHeader::new(app.t(StrKey::HomeRamaArchive))
            .default_open(true)
            .show(ui, |ui| {
                let (indexed, last_sync) = match &app.sync_status {
                    Some(status) => (
                        status.records_total_indexed,
                        app.format_epoch(status.last_sync_at_ms),
                    ),
                    None => (0, app.t(StrKey::Never).to_owned()),
                };
                ui.label(format!(
                    "{} {} • {} {}",
                    format::group_int(indexed as i64, app.ui.lang),
                    app.t(StrKey::WorksCount),
                    app.bookmarks.len(),
                    app.t(StrKey::RamaBookmarkedWorks)
                ));
                ui.label(format!("{}: {}", app.t(StrKey::LastSync), last_sync));
                if let Some(stats) = &app.rama_statistics {
                    ui.label(format!(
                        "{}: {} / {}",
                        app.t(StrKey::StatsDownloaded),
                        format::group_int(stats.attachments_downloaded as i64, app.ui.lang),
                        format::group_int(stats.attachments_total as i64, app.ui.lang),
                    ));
                    ui.label(format!(
                        "{}: {}",
                        app.t(StrKey::StatsDatabase),
                        format::format_bytes(stats.database_bytes, app.ui.lang),
                    ));
                }
                if ui.button(app.t(StrKey::NavRama)).clicked() {
                    app.page = Page::Rama;
                }
            });

        // --- Portal ---
        egui::CollapsingHeader::new(app.t(StrKey::HomePortalStatus))
            .default_open(true)
            .show(ui, |ui| {
                let selector_text = match app.selector_status {
                    unimal_model::SelectorProfileStatus::Verified => {
                        app.t(StrKey::SelectorVerified)
                    }
                    unimal_model::SelectorProfileStatus::UserImported => {
                        app.t(StrKey::SelectorImported)
                    }
                    unimal_model::SelectorProfileStatus::UnverifiedDefault => {
                        app.t(StrKey::SelectorUnverified)
                    }
                };
                ui.label(selector_text);
                let unread = app.grade_events.iter().filter(|e| !e.is_read).count();
                if unread > 0 {
                    ui.label(
                        RichText::new(format!(
                            "{}: {}",
                            app.t(StrKey::HomeGradeChanges),
                            format::group_int(unread as i64, app.ui.lang)
                        ))
                        .strong(),
                    );
                }
                if ui.button(app.t(StrKey::NavPortal)).clicked() {
                    app.page = Page::Portal;
                }
            });

        // --- Pemeriksaan mandiri ---
        egui::CollapsingHeader::new(app.t(StrKey::HomeSelfCheck)).show(ui, |ui| {
            for item in &app.self_check {
                let mark = if item.ok { "✓" } else { "✗" };
                ui.label(format!("{} {} — {}", mark, item.name, item.detail));
            }
            if app.self_check.is_empty() {
                ui.label(app.t(StrKey::Empty));
            }
        });

        // --- Pintasan direktori ---
        egui::CollapsingHeader::new(app.t(StrKey::DirectoryTitle))
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let links: Vec<(String, String)> = app
                        .directory
                        .iter()
                        .take(8)
                        .map(|link| (link.label.clone(), link.url.clone()))
                        .collect();
                    for (label, url) in links {
                        if ui.button(label).clicked() {
                            app.open_url(&url);
                        }
                    }
                });
            });
    });
}
