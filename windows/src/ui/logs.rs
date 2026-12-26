//! Penampil log tersensor (sudah disensor engine; bukan log mentah).

use crate::state::app_state::App;
use crate::state::i18n::StrKey;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    ui.heading(app.t(StrKey::LogsTitle));
    ui.horizontal(|ui| {
        if ui.button(app.t(StrKey::LogsRefresh)).clicked() {
            if let Some(engine) = &app.engine {
                app.logs = engine.get_redacted_logs();
            }
        }
        if ui.button(app.t(StrKey::CopyText)).clicked() {
            let text = app.logs.join("\n");
            ui.ctx().copy_text(text);
            app.status_message = Some(app.t(StrKey::LogsCopied).to_owned());
        }
    });
    ui.separator();
    if app.logs.is_empty() {
        ui.label(app.t(StrKey::LogsEmpty));
        return;
    }
    egui::ScrollArea::vertical().show(ui, |ui| {
        for line in &app.logs {
            ui.label(egui::RichText::new(line).monospace().small());
        }
    });
}
