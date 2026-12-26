//! Format angka, byte, waktu (lokasi ID/EN). Angka untuk SKS/IPK/jam
//! dirender monospace di UI agar tabular (`tnum` padanan egui).

use super::i18n::Lang;

/// Pemisah ribuan per bahasa (ID: `.`, EN: `,`).
fn group_sep(lang: Lang) -> char {
    match lang {
        Lang::Id => '.',
        Lang::En => ',',
    }
}

/// Mengelompokkan bilangan bulat per tiga digit.
pub fn group_int(value: i64, lang: Lang) -> String {
    let negative = value < 0;
    let digits = value.unsigned_abs().to_string();
    let sep = group_sep(lang);
    let mut out = String::new();
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (digits.len() - idx).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(ch);
    }
    if negative {
        format!("-{out}")
    } else {
        out
    }
}

/// Ukuran berkas ringkas: `1,2 MiB` (ID) / `1.2 MiB` (EN).
pub fn format_bytes(bytes: u64, lang: Lang) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        return format!("{} {}", group_int(bytes as i64, lang), UNITS[unit]);
    }
    format!("{} {}", format_decimal(value, lang, 1), UNITS[unit])
}

/// Desimal dengan digit tetap; ID memakai koma.
pub fn format_decimal(value: f64, lang: Lang, digits: usize) -> String {
    let raw = format!("{value:.digits$}");
    match lang {
        Lang::Id => raw.replace('.', ","),
        Lang::En => raw,
    }
}

/// IPK/IPS dua digit.
pub fn format_gpa(value: f64, lang: Lang) -> String {
    format_decimal(value, lang, 2)
}

/// Menit-sejak-tengah-malam → `HH:MM` (WIB).
pub fn format_minutes(minute: i32) -> String {
    let minute = minute.rem_euclid(24 * 60);
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// Epoch ms UTC → `YYYY-MM-DD HH:MM` UTC (algoritma sipil Hinnant).
pub fn format_epoch_ms(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let day_secs = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        day_secs / 3600,
        (day_secs % 3600) / 60
    )
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Parse angka yang ditulis user (koma atau titik untuk desimal).
pub fn parse_decimal(text: &str) -> Option<f64> {
    let cleaned = text.trim().replace(',', ".");
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<f64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouping_and_decimal_locale() {
        assert_eq!(group_int(1_248, Lang::Id), "1.248");
        assert_eq!(group_int(1_248, Lang::En), "1,248");
        assert_eq!(format_gpa(3.74, Lang::Id), "3,74");
        assert_eq!(format_gpa(3.74, Lang::En), "3.74");
        assert_eq!(format_minutes(8 * 60), "08:00");
        assert_eq!(format_bytes(512, Lang::En), "512 B");
        assert!(format_bytes(1_048_576, Lang::En).starts_with("1.0"));
        assert_eq!(parse_decimal("3,74"), Some(3.74));
        assert_eq!(parse_decimal("3.74"), Some(3.74));
        assert_eq!(parse_decimal("abc"), None);
    }

    #[test]
    fn epoch_known_values() {
        assert_eq!(format_epoch_ms(0), "1970-01-01 00:00 UTC");
        assert_eq!(format_epoch_ms(1_735_689_600_000), "2025-01-01 00:00 UTC");
    }
}
