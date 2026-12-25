//! Akademik: Kalkulator IPS/IPK What-If, Target IPS, skenario,
//! Direktori resmi, dan Cache Cleaner.

use egui::RichText;

use crate::state::app_state::{
    policy_from_index, preset_from_index, rows_to_courses, App, GpaInputError, GpaRow, GRADES,
};
use crate::state::format;
use crate::state::i18n::StrKey;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    ui.heading(app.t(StrKey::NavTools));
    egui::ScrollArea::vertical()
        .id_salt("tools-scroll")
        .show(ui, |ui| {
            show_gpa(app, ui);
            ui.separator();
            show_target(app, ui);
            ui.separator();
            show_scenarios(app, ui);
            ui.separator();
            show_directory(app, ui);
            ui.separator();
            show_cache(app, ui);
        });
}

fn show_gpa(app: &mut App, ui: &mut egui::Ui) {
    ui.label(RichText::new(app.t(StrKey::ToolsGpaTitle)).strong());
    ui.label(app.t(StrKey::GpaSimulatorNote));

    // Header kolom
    ui.horizontal(|ui| {
        ui.label(RichText::new(app.t(StrKey::CourseName)).strong());
        ui.label(RichText::new(app.t(StrKey::CourseCode)).strong());
        ui.label(RichText::new(app.t(StrKey::Sks)).strong());
        ui.label(RichText::new(app.t(StrKey::Grade)).strong());
        ui.label(RichText::new(app.t(StrKey::Retake)).strong());
    });

    let hint_name = app.t(StrKey::CourseName);
    let hint_code = app.t(StrKey::CourseCode);
    let label_remove = app.t(StrKey::Remove);
    let mut remove_index: Option<usize> = None;
    for (idx, row) in app.gpa_rows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut row.name)
                    .hint_text(hint_name.clone())
                    .desired_width(200.0),
            );
            ui.add(
                egui::TextEdit::singleline(&mut row.code)
                    .hint_text(hint_code.clone())
                    .desired_width(80.0),
            );
            ui.add(
                egui::TextEdit::singleline(&mut row.sks)
                    .desired_width(40.0),
            );
            egui::ComboBox::from_id_salt(format!("grade-{idx}"))
                .selected_text(row.grade.clone())
                .show_ui(ui, |ui| {
                    for grade in GRADES {
                        ui.selectable_value(&mut row.grade, grade.to_owned(), grade);
                    }
                });
            ui.checkbox(&mut row.retake, "");
            if ui.button(label_remove.clone()).clicked() {
                remove_index = Some(idx);
            }
        });
    }
    if let Some(idx) = remove_index {
        if idx < app.gpa_rows.len() {
            app.gpa_rows.remove(idx);
        }
    }
    if ui.button(app.t(StrKey::AddCourse)).clicked() {
        app.gpa_rows.push(GpaRow::default());
    }

    ui.horizontal(|ui| {
        let preset_keys = [
            StrKey::PresetIndonesia,
            StrKey::PresetPlusMinus,
            StrKey::PresetCustom,
        ];
        egui::ComboBox::from_label(app.t(StrKey::Preset))
            .selected_text(app.t(preset_keys[app.gpa_preset_index.min(2)]))
            .show_ui(ui, |ui| {
                for (idx, key) in preset_keys.iter().enumerate() {
                    let label = app.t(*key);
                    ui.selectable_value(&mut app.gpa_preset_index, idx, label);
                }
            });
        let policy_keys = [StrKey::PolicyBest, StrKey::PolicyLast, StrKey::PolicyAll];
        egui::ComboBox::from_label(app.t(StrKey::Policy))
            .selected_text(app.t(policy_keys[app.gpa_policy_index.min(2)]))
            .show_ui(ui, |ui| {
                for (idx, key) in policy_keys.iter().enumerate() {
                    let label = app.t(*key);
                    ui.selectable_value(&mut app.gpa_policy_index, idx, label);
                }
            });
        if ui.button(app.t(StrKey::Compute)).clicked() {
            compute_gpa(app);
        }
    });

    if let Some(err) = app.gpa_error {
        let key = match err {
            GpaInputError::EmptyName => StrKey::GpaErrName,
            GpaInputError::BadSks => StrKey::GpaErrSks,
            GpaInputError::BadGrade => StrKey::GpaErrGrade,
        };
        ui.label(
            RichText::new(app.t(key)).color(egui::Color32::from_rgb(0xBA, 0x1A, 0x1A)),
        );
    }
    if let Some(result) = &app.gpa_result {
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new(format::format_gpa(result.ips, app.ui.lang)).monospace().heading());
            ui.label(RichText::new(format::format_gpa(result.ipk, app.ui.lang)).monospace().heading());
        });
        ui.label(format!(
            "{}: {} • {}: {} • {}: {}",
            app.t(StrKey::TotalSks),
            format::group_int(result.total_sks, app.ui.lang),
            app.t(StrKey::PassedSks),
            format::group_int(result.total_sks_lulus, app.ui.lang),
            app.t(StrKey::WeightedPoints),
            format::group_int(result.weighted_points, app.ui.lang),
        ));
        let scale_key = if result.scale_is_official {
            StrKey::ScaleOfficial
        } else {
            StrKey::ScaleUnofficial
        };
        ui.label(app.t(scale_key));
        if !result.excluded.is_empty() {
            ui.label(RichText::new(app.t(StrKey::ExcludedCourses)).strong());
            for name in &result.excluded {
                ui.label(format!("• {name}"));
            }
        }
    }
}

fn compute_gpa(app: &mut App) {
    let Some(engine) = app.engine.clone() else {
        return;
    };
    match rows_to_courses(&app.gpa_rows) {
        Ok(courses) => {
            let preset = preset_from_index(app.gpa_preset_index);
            let policy = policy_from_index(app.gpa_policy_index);
            match engine.compute_gpa_what_if(&courses, preset, policy) {
                Ok(result) => {
                    app.gpa_result = Some(result);
                    app.gpa_error = None;
                }
                Err(err) => {
                    let code = err.code().to_owned();
                    app.error_message = Some(app.err_text(&code));
                }
            }
        }
        Err(err) => {
            app.gpa_error = Some(err);
            app.gpa_result = None;
        }
    }
}

fn show_target(app: &mut App, ui: &mut egui::Ui) {
    ui.label(RichText::new(app.t(StrKey::TargetTitle)).strong());
    ui.horizontal(|ui| {
        ui.label(app.t(StrKey::CurrentSks));
        ui.add(egui::TextEdit::singleline(&mut app.target_current_sks).desired_width(70.0));
        ui.label(app.t(StrKey::CurrentGpa));
        ui.add(egui::TextEdit::singleline(&mut app.target_current_gpa).desired_width(70.0));
        ui.label(app.t(StrKey::RemainingSks));
        ui.add(egui::TextEdit::singleline(&mut app.target_remaining_sks).desired_width(70.0));
        ui.label(app.t(StrKey::TargetGpa));
        ui.add(egui::TextEdit::singleline(&mut app.target_gpa).desired_width(70.0));
        if ui.button(app.t(StrKey::ComputeTarget)).clicked() {
            compute_target(app);
        }
    });
    if app.target_error {
        ui.label(
            RichText::new(app.t(StrKey::Error)).color(egui::Color32::from_rgb(0xBA, 0x1A, 0x1A)),
        );
    }
    if let Some(result) = &app.target_result {
        if result.target_reachable {
            ui.label(format!(
                "{} {}",
                app.t(StrKey::TargetReachable),
                result
                    .required_ips_display
                    .map(|v| format::format_gpa(v, app.ui.lang))
                    .unwrap_or_else(|| "—".to_owned())
            ));
        } else {
            ui.label(format!(
                "{} {}",
                app.t(StrKey::TargetUnreachable),
                format::format_gpa(result.max_reachable_gpa, app.ui.lang)
            ));
        }
        ui.label(format!(
            "{}: {}",
            app.t(StrKey::MaxReachable),
            format::format_gpa(result.max_reachable_gpa, app.ui.lang)
        ));
    }
}

fn compute_target(app: &mut App) {
    let Some(engine) = app.engine.clone() else {
        return;
    };
    let parse_i64 = |s: &str| s.trim().parse::<i64>().ok();
    let (Some(cur_sks), Some(cur_gpa), Some(rem_sks), Some(target)) = (
        parse_i64(&app.target_current_sks),
        format::parse_decimal(&app.target_current_gpa),
        parse_i64(&app.target_remaining_sks),
        format::parse_decimal(&app.target_gpa),
    ) else {
        app.target_error = true;
        app.target_result = None;
        return;
    };
    match engine.compute_target_ips(cur_sks, cur_gpa, rem_sks, target) {
        Ok(result) => {
            app.target_result = Some(result);
            app.target_error = false;
        }
        Err(err) => {
            let code = err.code().to_owned();
            app.error_message = Some(app.err_text(&code));
            app.target_error = true;
        }
    }
}

fn show_scenarios(app: &mut App, ui: &mut egui::Ui) {
    ui.label(RichText::new(app.t(StrKey::Scenarios)).strong());
    ui.horizontal(|ui| {
        ui.label(app.t(StrKey::ScenarioLabel));
        let hint_scenario = app.t(StrKey::ScenarioLabel);
        ui.add(
            egui::TextEdit::singleline(&mut app.scenario_label)
                .hint_text(hint_scenario)
                .desired_width(240.0),
        );
        if ui.button(app.t(StrKey::SaveScenario)).clicked() {
            save_scenario(app);
        }
    });
    let mut delete_id: Option<String> = None;
    let mut load_id: Option<String> = None;
    for scenario in &app.scenarios {
        ui.horizontal(|ui| {
            ui.label(format!(
                "{} ({})",
                scenario.label,
                format::format_epoch_ms(scenario.updated_at_ms)
            ));
            if ui.button(app.t(StrKey::LoadScenario)).clicked() {
                load_id = Some(scenario.id.clone());
            }
            if ui.button(app.t(StrKey::Delete)).clicked() {
                delete_id = Some(scenario.id.clone());
            }
        });
    }
    if let Some(id) = delete_id {
        if let Some(engine) = app.engine.clone() {
            match engine.delete_gpa_scenario(&id) {
                Ok(_) => app.refresh_all(),
                Err(err) => {
                    let code = err.code().to_owned();
                    app.error_message = Some(app.err_text(&code));
                }
            }
        }
    }
    if let Some(id) = load_id {
        if let Some(scenario) = app.scenarios.iter().find(|s| s.id == id).cloned() {
            app.gpa_rows = scenario
                .courses
                .iter()
                .map(|c| GpaRow {
                    name: c.name.clone(),
                    code: c.code.clone().unwrap_or_default(),
                    sks: c.sks.to_string(),
                    grade: c.grade_letter.clone(),
                    retake: c.is_retake,
                })
                .collect();
            if app.gpa_rows.is_empty() {
                app.gpa_rows.push(GpaRow::default());
            }
        }
    }
}

fn save_scenario(app: &mut App) {
    let (Some(engine), label) = (app.engine.clone(), app.scenario_label.trim().to_owned()) else {
        return;
    };
    if label.is_empty() {
        app.error_message = Some(app.err_text("E_INVALID_INPUT"));
        return;
    }
    let courses = match rows_to_courses(&app.gpa_rows) {
        Ok(courses) => courses,
        Err(err) => {
            app.gpa_error = Some(err);
            return;
        }
    };
    let id = format!("scenario-{}", engine.now_ms());
    match engine.save_gpa_scenario(&id, &label, &courses) {
        Ok(()) => {
            app.status_message = Some(app.t(StrKey::Saved).to_owned());
            app.refresh_all();
        }
        Err(err) => {
            let code = err.code().to_owned();
            app.error_message = Some(app.err_text(&code));
        }
    }
}

fn show_directory(app: &mut App, ui: &mut egui::Ui) {
    ui.label(RichText::new(app.t(StrKey::DirectoryTitle)).strong());
    let links: Vec<(String, String, Option<bool>)> = app
        .directory
        .iter()
        .map(|link| (link.label.clone(), link.url.clone(), link.supports_https))
        .collect();
    for (label, url, https) in links {
        ui.horizontal(|ui| {
            ui.label(&label);
            ui.label(RichText::new(&url).monospace().small());
            if https == Some(false) {
                ui.label(RichText::new(app.t(StrKey::HttpWarningShort)).strong());
            }
            if ui.button(app.t(StrKey::Open)).clicked() {
                if url.starts_with("http://") && !app.http_acknowledged {
                    app.http_action = Some(crate::state::app_state::HttpAction::OpenUrl(url));
                } else {
                    app.open_url(&url);
                }
            }
        });
    }
    if app.directory.is_empty() {
        ui.label(app.t(StrKey::Empty));
    }
}

fn show_cache(app: &mut App, ui: &mut egui::Ui) {
    ui.label(RichText::new(app.t(StrKey::CacheTitle)).strong());
    match &app.cache {
        Some(cache) => {
            ui.label(format!(
                "{}: {} • {} {}",
                app.t(StrKey::CacheBreakdown),
                format::format_bytes(cache.total_bytes, app.ui.lang),
                format::group_int(cache.file_count as i64, app.ui.lang),
                app.t(StrKey::WorksCount)
            ));
        }
        None => {
            ui.label(app.t(StrKey::Empty));
        }
    }
    let cache_include_label = app.t(StrKey::CacheIncludeBookmarked);
    ui.checkbox(&mut app.cache_include_bookmarked, cache_include_label);
    if ui.button(app.t(StrKey::CacheClear)).clicked() {
        if let Some(engine) = app.engine.clone() {
            let include = app.cache_include_bookmarked;
            match engine.clear_pdf_cache(include) {
                Ok(freed) => {
                    app.cache_message = Some(format!(
                        "{}: {}",
                        app.t(StrKey::CacheCleared),
                        format::format_bytes(freed, app.ui.lang)
                    ));
                    app.refresh_all();
                }
                Err(err) => {
                    let code = err.code().to_owned();
                    app.error_message = Some(app.err_text(&code));
                }
            }
        }
    }
    if let Some(message) = &app.cache_message {
        ui.label(message);
    }
}
