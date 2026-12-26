//! Palet tema "Unimal One" — Forest Green akademik (BAB 4 prompt).
//! Token yang sama dipakai Android (`ui/theme/Theme.kt`).

use egui::{Color32, Visuals};
use serde::{Deserialize, Serialize};

/// Mode tema yang dipilih pengguna.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
    Amoled,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb(
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
    )
}

/// Membangun `egui::Visuals` dari mode tema + preferensi sistem.
pub fn visuals(mode: ThemeMode, system_dark: bool) -> Visuals {
    match mode {
        ThemeMode::Light => light(),
        ThemeMode::Dark => dark(false),
        ThemeMode::Amoled => dark(true),
        ThemeMode::System => {
            if system_dark {
                dark(false)
            } else {
                light()
            }
        }
    }
}

fn light() -> Visuals {
    let mut v = Visuals::light();
    v.panel_fill = rgb(0xF7F9F7);
    v.window_fill = rgb(0xFFFFFF);
    v.faint_bg_color = rgb(0xE9EFEA);
    v.extreme_bg_color = rgb(0xFFFFFF);
    v.code_bg_color = rgb(0xE9EFEA);
    v.hyperlink_color = rgb(0x145C3E);
    v.selection.bg_fill = rgb(0x145C3E);
    v.selection.stroke.color = rgb(0xFFFFFF);
    v.override_text_color = Some(rgb(0x181D1A));
    v.widgets.noninteractive.bg_fill = rgb(0xF7F9F7);
    v.widgets.inactive.bg_fill = rgb(0xCBEED9);
    v.widgets.hovered.bg_fill = rgb(0xBFE5D0);
    v.widgets.active.bg_fill = rgb(0x145C3E);
    v.widgets.active.fg_stroke.color = rgb(0xFFFFFF);
    v
}

fn dark(amoled: bool) -> Visuals {
    let mut v = Visuals::dark();
    let surface = if amoled { 0x000000 } else { 0x0E1310 };
    let container = if amoled { 0x111613 } else { 0x19201B };
    v.panel_fill = rgb(surface);
    v.window_fill = rgb(if amoled { 0x000000 } else { 0x151B17 });
    v.faint_bg_color = rgb(container);
    v.extreme_bg_color = rgb(container);
    v.code_bg_color = rgb(container);
    v.hyperlink_color = rgb(0x86D9AF);
    v.selection.bg_fill = rgb(0x0F4730);
    v.selection.stroke.color = rgb(0x86D9AF);
    v.override_text_color = Some(rgb(0xE1E7E3));
    v.widgets.noninteractive.bg_fill = rgb(surface);
    v.widgets.inactive.bg_fill = rgb(container);
    v.widgets.hovered.bg_fill = rgb(0x223128);
    v.widgets.active.bg_fill = rgb(0x0F4730);
    v.widgets.active.fg_stroke.color = rgb(0xE1E7E3);
    v
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_modes_produce_visuals() {
        for mode in [
            ThemeMode::System,
            ThemeMode::Light,
            ThemeMode::Dark,
            ThemeMode::Amoled,
        ] {
            let _ = visuals(mode, true);
            let _ = visuals(mode, false);
        }
        assert_eq!(visuals(ThemeMode::Amoled, false).panel_fill, rgb(0x000000));
    }
}
