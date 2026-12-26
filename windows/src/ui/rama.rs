//! Explorer RAMA 3-pane: filter | hasil FTS5 lokal | detail + lampiran.

use std::path::Path;

use egui::RichText;
use unimal_model::{ExportFormat, SyncMode};

use crate::state::app_state::App;
use crate::state::bridge::{self, DownloadUi};
use crate::state::format;
use crate::state::i18n::StrKey;

fn mode_from_index(index: usize) -> SyncMode {
    match index {
        0 => SyncMode::QuickRecent,
        2 => SyncMode::Full,
        _ => SyncMode::Incremental,
    }
}

fn mode_key(mode: SyncMode) -> StrKey {
    match mode {
        SyncMode::QuickRecent => StrKey::ModeQuick,
        SyncMode::Incremental => StrKey::ModeIncremental,
        SyncMode::Full => StrKey::ModeFull,
    }
}

/// Ekspor record terpilih (dipakai tombol & Ctrl+E).
pub fn export_selected(app: &mut App, format: ExportFormat) {
    let (Some(engine), Some(record)) = (app.engine.clone(), app.selected.clone()) else {
        return;
    };
    let ext = match format {
        ExportFormat::Ris => "ris",
        ExportFormat::BibTex => "bib",
        ExportFormat::Csv => "csv",
    };
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(format!("unimal-one-export.{ext}"))
        .save_file()
    else {
        return;
    };
    match engine.export_records(std::slice::from_ref(&record.oai_identifier), format) {
        Ok(bytes) => match std::fs::write(&path, bytes) {
            Ok(()) => {
                app.status_message = Some(app.t(StrKey::Saved).to_owned());
            }
            Err(err) => {
                app.error_message = Some(err.to_string());
            }
        },
        Err(err) => {
            let code = err.code().to_owned();
            app.error_message = Some(app.err_text(&code));
        }
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    ui.heading(app.t(StrKey::NavRama));
    ui.add_space(4.0);

    // --- Bar pencarian & sinkronisasi ---
    ui.horizontal(|ui| {
        let hint_search = app.t(StrKey::RamaSearchHint);
        let query = ui.add(
            egui::TextEdit::singleline(&mut app.filters.query)
                .hint_text(hint_search)
                .desired_width(360.0),
        );
        if ui.button(app.t(StrKey::RamaSearch)).clicked() || (query.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
            app.do_search(false);
        }
        ui.separator();
        egui::ComboBox::from_label(app.t(StrKey::SyncMode))
            .selected_text(app.t(mode_key(mode_from_index(app.sync_mode_index))))
            .show_ui(ui, |ui| {
                for (idx, mode) in [
                    SyncMode::QuickRecent,
                    SyncMode::Incremental,
                    SyncMode::Full,
                ]
                .iter()
                .enumerate()
                {
                    let label = app.t(mode_key(*mode));
                    ui.selectable_value(&mut app.sync_mode_index, idx, label);
                }
            });
        if ui.button(app.t(StrKey::SyncNow)).clicked() {
            let mode = mode_from_index(app.sync_mode_index);
            app.start_sync(mode);
        }
        if ui.button(app.t(StrKey::SyncPause)).clicked() {
            app.pause_sync();
        }
        if ui.button(app.t(StrKey::SyncSets)).clicked() {
            if let Some(engine) = app.engine.clone() {
                bridge::spawn_sync_sets(engine, app.async_tx.clone());
            }
        }
    });

    // Status sync ringkas
    if let Some(status) = &app.sync_status {
        ui.label(format!(
            "{}: {:?} • {} {} • {} {}",
            app.t(StrKey::HomeSyncStatus),
            status.state,
            format::group_int(status.pages_fetched_session as i64, app.ui.lang),
            app.t(StrKey::SyncPages),
            format::group_int(status.records_total_indexed as i64, app.ui.lang),
            app.t(StrKey::SyncRecords)
        ));
    }
    if let Ok(state) = app.sync_ui.lock() {
        if state.running {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!(
                    "{} {} • {} {}",
                    state.pages,
                    app.t(StrKey::SyncPages),
                    state.records,
                    app.t(StrKey::SyncRecords)
                ));
            });
        }
        if let Some(code) = &state.last_error {
            ui.label(RichText::new(app.err_text(code)).color(egui::Color32::from_rgb(0xBA, 0x1A, 0x1A)));
        }
    }

    // --- Panel filter ---
    ui.separator();
    ui.label(RichText::new(app.t(StrKey::RamaFilters)).strong());
    ui.horizontal_wrapped(|ui| {
        // Jenjang
        egui::ComboBox::from_label(app.t(StrKey::RamaLevel))
            .selected_text(
                app.filters
                    .level_label
                    .clone()
                    .unwrap_or_else(|| app.t(StrKey::RamaLevelAll).to_owned()),
            )
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(app.filters.level_label.is_none(), app.t(StrKey::RamaLevelAll))
                    .clicked()
                {
                    app.filters.level_label = None;
                }
                for level in ["D3", "S1", "S2", "S3"] {
                    if ui
                        .selectable_label(app.filters.level_label.as_deref() == Some(level), level)
                        .clicked()
                    {
                        app.filters.level_label = Some(level.to_owned());
                    }
                }
            });
        // Prodi
        let prodi_label = match &app.filters.prodi_code {
            Some(code) => app
                .departments
                .iter()
                .find(|d| &d.code == code)
                .map(|d| format!("{} ({})", d.display_name, d.code))
                .unwrap_or_else(|| code.clone()),
            None => app.t(StrKey::RamaProdiAll).to_owned(),
        };
        egui::ComboBox::from_label(app.t(StrKey::RamaProdi))
            .selected_text(prodi_label)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(app.filters.prodi_code.is_none(), app.t(StrKey::RamaProdiAll))
                    .clicked()
                {
                    app.filters.prodi_code = None;
                }
                for dept in &app.departments {
                    let label = format!("{} ({})", dept.display_name, dept.code);
                    if ui
                        .selectable_label(
                            app.filters.prodi_code.as_deref() == Some(dept.code.as_str()),
                            label,
                        )
                        .clicked()
                    {
                        app.filters.prodi_code = Some(dept.code.clone());
                    }
                }
            });
        // Published only
        let published_label = app.t(StrKey::RamaStatusPublished);
        let fulltext_label = app.t(StrKey::RamaFullTextOnly);
        let bookmarks_label = app.t(StrKey::RamaBookmarksOnly);
        ui.checkbox(&mut app.filters.published_only, published_label);
        ui.checkbox(&mut app.filters.full_text_only, fulltext_label);
        ui.checkbox(&mut app.filters.bookmarks_only, bookmarks_label);
        ui.label(app.t(StrKey::RamaYearFrom));
        ui.add(egui::TextEdit::singleline(&mut app.filters.year_from_text).desired_width(56.0));
        ui.label(app.t(StrKey::RamaYearTo));
        ui.add(egui::TextEdit::singleline(&mut app.filters.year_to_text).desired_width(56.0));
        if ui.button(app.t(StrKey::RamaSearch)).clicked() {
            app.do_search(false);
            app.refresh_all();
        }
        if ui.button(app.t(StrKey::RamaClearFilters)).clicked() {
            app.filters = crate::state::app_state::RamaFiltersUi::default();
            app.do_search(false);
        }
    });

    // --- Hasil + detail (2 pane di bawah filter; filter = pane ketiga) ---
    ui.separator();
    let total_label = if app.filters.bookmarks_only {
        format!(
            "{}: {}",
            app.t(StrKey::RamaBookmarkedWorks),
            app.bookmarks.len()
        )
    } else {
        format!(
            "{}: {} {}",
            app.t(StrKey::RamaResults),
            format::group_int(app.hits_total as i64, app.ui.lang),
            app.t(StrKey::WorksCount)
        )
    };
    ui.label(RichText::new(total_label).strong());

    ui.columns(2, |columns| {
        // Kolom hasil
        egui::ScrollArea::vertical()
            .id_salt("rama-results")
            .show(&mut columns[0], |ui| {
                if app.filters.bookmarks_only {
                    if app.bookmarks.is_empty() {
                        ui.label(app.t(StrKey::RamaNoResults));
                    }
                    let ids: Vec<(String, String, Option<i32>, bool)> = app
                        .bookmarks
                        .iter()
                        .map(|r| {
                            (
                                r.oai_identifier.clone(),
                                r.title_clean.clone(),
                                r.pub_year,
                                r.is_bookmarked,
                            )
                        })
                        .collect();
                    for (oai, title, year, bookmarked) in ids {
                        let selected = app
                            .selected
                            .as_ref()
                            .map(|r| r.oai_identifier == oai)
                            .unwrap_or(false);
                        if ui.selectable_label(selected, title.clone()).clicked() {
                            app.load_detail(&oai);
                        }
                        if let Some(year) = year {
                            ui.label(
                                RichText::new(format::group_int(year as i64, app.ui.lang))
                                    .monospace()
                                    .small(),
                            );
                        }
                        ui.label(if bookmarked { "★" } else { "☆" });
                    }
                } else {
                    if app.hits.is_empty() {
                        ui.label(app.t(StrKey::RamaNoResults));
                    }
                    let hits: Vec<(String, String, Option<i32>, Option<String>)> = app
                        .hits
                        .iter()
                        .map(|h| {
                            (
                                h.oai_identifier.clone(),
                                h.title_clean.clone(),
                                h.pub_year,
                                h.prodi_name.clone(),
                            )
                        })
                        .collect();
                    for (oai, title, year, prodi) in hits {
                        let selected = app
                            .selected
                            .as_ref()
                            .map(|r| r.oai_identifier == oai)
                            .unwrap_or(false);
                        if ui.selectable_label(selected, title.clone()).clicked() {
                            app.load_detail(&oai);
                        }
                        let mut meta = String::new();
                        if let Some(year) = year {
                            meta.push_str(&format::group_int(year as i64, app.ui.lang));
                        }
                        if let Some(prodi) = prodi {
                            if !meta.is_empty() {
                                meta.push_str(" • ");
                            }
                            meta.push_str(&prodi);
                        }
                        if !meta.is_empty() {
                            ui.label(RichText::new(meta).small().weak());
                        }
                    }
                    if app.hits_has_more
                        && ui.button(app.t(StrKey::RamaSearch)).clicked()
                    {
                        app.do_search(true);
                    }
                }
            });

        // Kolom detail
        egui::ScrollArea::vertical()
            .id_salt("rama-detail")
            .show(&mut columns[1], |ui| {
                show_detail(app, ui);
            });
    });
}

fn show_detail(app: &mut App, ui: &mut egui::Ui) {
    let Some(record) = app.selected.clone() else {
        ui.label(app.t(StrKey::Empty));
        return;
    };
    let tier_key = match record.tier {
        unimal_model::AttachmentTier::FullPdf => StrKey::TierFull,
        unimal_model::AttachmentTier::Partial => StrKey::TierPartial,
        unimal_model::AttachmentTier::MetadataOnly => StrKey::TierMetadataOnly,
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(app.t(tier_key)).strong());
        if let Some(level) = &record.qualification_level {
            ui.label(RichText::new(format!("{level:?}")).strong());
        }
        ui.label(format!("{:?}", record.status));
        if record.title_is_ocr_noisy {
            ui.label(RichText::new(app.t(StrKey::OcrWarning)).strong());
        }
        if record.is_deleted {
            ui.label(RichText::new(app.t(StrKey::Error)).strong());
        }
    });
    ui.heading(&record.title_clean);
    let mut meta = String::new();
    if let Some(year) = record.pub_year {
        meta.push_str(&format::group_int(year as i64, app.ui.lang));
    }
    if let Some(prodi) = &record.prodi_name {
        if !meta.is_empty() {
            meta.push_str(" • ");
        }
        meta.push_str(prodi);
    }
    if let Some(code) = &record.prodi_code {
        meta.push_str(&format!(" ({code})"));
    }
    if !meta.is_empty() {
        ui.label(RichText::new(meta).monospace());
    }
    if !record.authors.is_empty() {
        let names: Vec<String> = record.authors.iter().map(|a| a.display.clone()).collect();
        ui.label(names.join(", "));
    }

    // Pembimbing (chip → ringkasan bimbingan)
    if !record.advisors.is_empty() {
        ui.label(RichText::new(app.t(StrKey::Advisors)).strong());
        ui.horizontal_wrapped(|ui| {
            for advisor in &record.advisors {
                if ui.button(advisor.display.clone()).clicked() {
                    load_advisor_summary(app, &advisor.display);
                    app.filters.query = advisor.display.clone();
                    app.filters.bookmarks_only = false;
                    app.do_search(false);
                }
            }
        });
    }
    if let Some(summary) = &app.advisor_summary {
        ui.separator();
        ui.label(RichText::new(app.t(StrKey::AdvisorWorks)).strong());
        ui.label(format!(
            "{}: {}",
            summary.display_names.join(", "),
            format::group_int(summary.thesis_count as i64, app.ui.lang)
        ));
        if !summary.coverage_note.is_empty() {
            ui.label(&summary.coverage_note);
        }
        for kw in summary.top_keywords.iter().take(8) {
            ui.label(format!("• {} ({})", kw.keyword, kw.count));
        }
    }

    // Abstrak
    ui.separator();
    ui.label(RichText::new(app.t(StrKey::Abstract)).strong());
    match record.abstract_clean.as_deref().or(record.abstract_raw.as_deref()) {
        Some(text) if !text.trim().is_empty() => {
            ui.label(text);
        }
        _ => {
            ui.label(app.t(StrKey::NoAbstract));
        }
    }

    // Aksi utama
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        let bookmark_label = if record.is_bookmarked {
            app.t(StrKey::Unbookmark)
        } else {
            app.t(StrKey::Bookmark)
        };
        if ui.button(bookmark_label).clicked() {
            app.toggle_selected_bookmark();
        }
        if ui.button(app.t(StrKey::ExportRis)).clicked() {
            export_selected(app, ExportFormat::Ris);
        }
        if ui.button(app.t(StrKey::ExportBib)).clicked() {
            export_selected(app, ExportFormat::BibTex);
        }
        if ui.button(app.t(StrKey::ExportCsv)).clicked() {
            export_selected(app, ExportFormat::Csv);
        }
        if let Some(url) = record.eprint_url.clone() {
            if ui.button(app.t(StrKey::OpenExternal)).clicked() {
                app.open_url(&url);
            }
        }
    });

    // Lampiran
    ui.separator();
    ui.label(RichText::new(app.t(StrKey::Attachments)).strong());
    for att in &record.attachments {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!(".{}", att.extension.to_uppercase())).strong());
            ui.label(&att.file_name);
            let access_key = match att.access_rights {
                unimal_model::AccessRights::Public => StrKey::PublicLabel,
                unimal_model::AccessRights::Restricted => StrKey::Restricted,
                unimal_model::AccessRights::Unknown => StrKey::Restricted,
            };
            ui.label(app.t(access_key));
            let att_id = att.id;
            if let Some(path) = &att.local_path {
                if ui.button(app.t(StrKey::DownloadedOpen)).clicked() {
                    if let Err(err) = open::that(Path::new(path)) {
                        app.error_message = Some(err.to_string());
                    }
                }
                if let Some(size) = att.local_size_bytes {
                    ui.label(RichText::new(format::format_bytes(size, app.ui.lang)).monospace());
                }
            } else if let Some(id) = att_id {
                let pending = app.downloads_pending.contains(&id);
                let download_state = app
                    .sync_ui
                    .lock()
                    .ok()
                    .and_then(|s| s.downloads.get(&id).cloned());
                if pending || matches!(download_state, Some(DownloadUi::Running { .. })) {
                    ui.label(app.t(StrKey::Downloading));
                    if ui.button(app.t(StrKey::Cancel)).clicked() {
                        if let Some(engine) = app.engine.clone() {
                            let _ = engine.cancel_download(id);
                        }
                    }
                } else if att.access_rights == unimal_model::AccessRights::Public
                    && ui.button(app.t(StrKey::DownloadDocument)).clicked()
                {
                    app.downloads_pending.insert(id);
                    if let Some(engine) = app.engine.clone() {
                        bridge::spawn_download(engine, id, app.async_tx.clone());
                    }
                }
                if let Some(DownloadUi::Failed(code)) = download_state {
                    ui.label(RichText::new(app.err_text(&code)).color(egui::Color32::from_rgb(0xBA, 0x1A, 0x1A)));
                }
            }
        });
    }
}

fn load_advisor_summary(app: &mut App, display_name: &str) {
    let Some(engine) = app.engine.clone() else {
        return;
    };
    let summaries = engine.list_advisors(true).unwrap_or_default();
    app.advisor_summary = summaries.into_iter().find(|summary| {
        summary.advisor_key == display_name
            || summary
                .display_names
                .iter()
                .any(|name| name == display_name)
    });
}
