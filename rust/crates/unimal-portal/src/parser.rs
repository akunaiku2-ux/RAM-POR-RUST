//! Parser HTML Portal berbasis profil selektor. Tidak pernah mengarang data.

use scraper::{ElementRef, Html, Selector};
use unimal_model::timeparse;
use unimal_model::{KhsCourse, KrsCourse, ScheduleDay, ScheduleEntry};

use crate::error::PortalError;
use crate::selectors::LoadedProfile;

/// Batas ukuran HTML yang diproses.
pub const MAX_HTML_BYTES: usize = 5 * 1024 * 1024;

/// Hasil parse beserta peringatan baris yang dilewati.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOutcome<T> {
    pub items: T,
    pub warnings: Vec<String>,
}

/// Hasil parse KHS.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedKhs {
    pub courses: Vec<KhsCourse>,
    pub ips: Option<f64>,
}

fn ensure_allowed(loaded: &LoadedProfile, html: &str) -> Result<(), PortalError> {
    if !loaded.status.can_parse() {
        return Err(PortalError::SelectorsNotVerified);
    }
    if html.len() > MAX_HTML_BYTES {
        return Err(PortalError::InvalidInput {
            field: "html".to_owned(),
            reason: format!("melebihi {MAX_HTML_BYTES} byte"),
        });
    }
    Ok(())
}

fn parse_selector(label: &str, raw: &str) -> Result<Selector, PortalError> {
    Selector::parse(raw).map_err(|_| PortalError::LayoutChanged {
        page: label.to_owned(),
    })
}

fn cell_texts(row: &ElementRef<'_>) -> Vec<String> {
    let Ok(cell_selector) = Selector::parse("td, th") else {
        return Vec::new();
    };
    row.select(&cell_selector)
        .map(|cell| {
            cell.text()
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

fn cell(cells: &[String], column: i64) -> Option<&str> {
    if column <= 0 {
        return None;
    }
    let index = usize::try_from(column - 1).ok()?;
    cells.get(index).map(String::as_str)
}

fn table_rows(
    document: &Html,
    page_label: &str,
    table_selector: &str,
    row_selector: &str,
) -> Result<Vec<Vec<String>>, PortalError> {
    let table = parse_selector(page_label, table_selector)?;
    let row_selector_parsed = parse_selector(
        page_label,
        if row_selector.is_empty() {
            "tr"
        } else {
            row_selector
        },
    )?;
    let mut out = Vec::new();
    let mut found_table = false;
    for element in document.select(&table) {
        found_table = true;
        for row in element.select(&row_selector_parsed) {
            let cells = cell_texts(&row);
            if cells.is_empty() {
                continue;
            }
            // Baris header dilewati bila sel pertama bukan data.
            out.push(cells);
        }
    }
    if !found_table {
        return Err(PortalError::LayoutChanged {
            page: page_label.to_owned(),
        });
    }
    Ok(out)
}

fn text_of(document: &Html, selector: &str) -> Option<String> {
    let parsed = Selector::parse(selector).ok()?;
    let element = document.select(&parsed).next()?;
    Some(
        element
            .text()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
    )
}

fn parse_decimal(raw: &str) -> Option<f64> {
    let normalized = raw.trim().replace(',', ".");
    let value: f64 = normalized.parse().ok()?;
    if (0.0..=4.0).contains(&value) {
        Some(value)
    } else {
        None
    }
}

/// Parse tabel jadwal kuliah.
pub fn parse_schedule(
    loaded: &LoadedProfile,
    html: &str,
) -> Result<ParseOutcome<Vec<ScheduleEntry>>, PortalError> {
    ensure_allowed(loaded, html)?;
    let profile = &loaded.profile.schedule;
    let document = Html::parse_document(html);
    let rows = table_rows(
        &document,
        "schedule",
        &profile.table_selector,
        &profile.row_selector,
    )?;
    let mut items = Vec::new();
    let mut warnings = Vec::new();
    for (index, cells) in rows.iter().enumerate() {
        let day_raw = cell(cells, profile.day_col);
        let time_raw = cell(cells, profile.time_col);
        let course_raw = cell(cells, profile.course_col);
        let (Some(day_raw), Some(time_raw), Some(course_raw)) = (day_raw, time_raw, course_raw)
        else {
            continue;
        };
        let Some(day) = ScheduleDay::parse(day_raw) else {
            warnings.push(format!("baris {}: hari tidak dikenali", index + 1));
            continue;
        };
        let Some((start_minute, end_minute)) = timeparse::parse_time_range(time_raw) else {
            warnings.push(format!("baris {}: jam tidak valid", index + 1));
            continue;
        };
        items.push(ScheduleEntry {
            day,
            start_minute,
            end_minute,
            course_name: course_raw.to_owned(),
            room: cell(cells, profile.room_col).map(ToOwned::to_owned),
            lecturer: cell(cells, profile.lecturer_col).map(ToOwned::to_owned),
        });
    }
    if items.is_empty() && !rows.is_empty() {
        return Err(PortalError::LayoutChanged {
            page: "schedule".to_owned(),
        });
    }
    Ok(ParseOutcome { items, warnings })
}

/// Parse tabel KRS.
pub fn parse_krs(
    loaded: &LoadedProfile,
    html: &str,
) -> Result<ParseOutcome<Vec<KrsCourse>>, PortalError> {
    ensure_allowed(loaded, html)?;
    let profile = &loaded.profile.krs;
    let document = Html::parse_document(html);
    let rows = table_rows(&document, "krs", &profile.table_selector, "tr")?;
    let mut items = Vec::new();
    let mut warnings = Vec::new();
    for (index, cells) in rows.iter().enumerate() {
        let (Some(code), Some(name), Some(sks_raw)) = (
            cell(cells, profile.code_col),
            cell(cells, profile.name_col),
            cell(cells, profile.sks_col),
        ) else {
            continue;
        };
        let Ok(sks) = sks_raw.trim().parse::<i64>() else {
            warnings.push(format!("baris {}: SKS tidak valid", index + 1));
            continue;
        };
        if !(1..=24).contains(&sks) {
            warnings.push(format!("baris {}: SKS di luar 1..=24", index + 1));
            continue;
        }
        items.push(KrsCourse {
            code: code.to_owned(),
            name: name.to_owned(),
            sks,
            class_label: cell(cells, profile.class_col).map(ToOwned::to_owned),
            status: cell(cells, profile.status_col).map(ToOwned::to_owned),
        });
    }
    Ok(ParseOutcome { items, warnings })
}

/// Parse tabel KHS beserta IPS bila selektornya tersedia.
pub fn parse_khs(
    loaded: &LoadedProfile,
    html: &str,
) -> Result<ParseOutcome<ParsedKhs>, PortalError> {
    ensure_allowed(loaded, html)?;
    let profile = &loaded.profile.khs;
    let document = Html::parse_document(html);
    let rows = table_rows(&document, "khs", &profile.table_selector, "tr")?;
    let mut items = Vec::new();
    let mut warnings = Vec::new();
    for (index, cells) in rows.iter().enumerate() {
        let (Some(code), Some(name), Some(sks_raw), Some(grade)) = (
            cell(cells, profile.code_col),
            cell(cells, profile.name_col),
            cell(cells, profile.sks_col),
            cell(cells, profile.grade_col),
        ) else {
            continue;
        };
        let Ok(sks) = sks_raw.trim().parse::<i64>() else {
            warnings.push(format!("baris {}: SKS tidak valid", index + 1));
            continue;
        };
        if !(1..=24).contains(&sks) {
            warnings.push(format!("baris {}: SKS di luar 1..=24", index + 1));
            continue;
        }
        let recognized = unimal_model::GradeLetter::parse(grade).is_some();
        if !recognized {
            warnings.push(format!("baris {}: huruf nilai tidak dikenali", index + 1));
        }
        items.push(KhsCourse {
            code: code.to_owned(),
            name: name.to_owned(),
            sks,
            grade_letter: grade.to_owned(),
            recognized_grade: recognized,
        });
    }
    let ips = if profile.ips_selector.is_empty() {
        None
    } else {
        text_of(&document, &profile.ips_selector).and_then(|raw| parse_decimal(&raw))
    };
    Ok(ParseOutcome {
        items: ParsedKhs {
            courses: items,
            ips,
        },
        warnings,
    })
}

/// `true` bila halaman yang diterima masih memperlihatkan form login.
#[must_use]
pub fn is_login_page(loaded: &LoadedProfile, html: &str) -> bool {
    let profile = &loaded.profile.login;
    if profile.form_selector.is_empty() {
        return false;
    }
    let Ok(selector) = Selector::parse(&profile.form_selector) else {
        return false;
    };
    Html::parse_document(html)
        .select(&selector)
        .next()
        .is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selectors::{DEFAULT_PROFILE_TOML, import_profile_toml};

    const SCHEDULE_HTML: &str =
        include_str!("../../../../fixtures/portal_anon/schedule_synthetic.html");
    const KHS_HTML: &str = include_str!("../../../../fixtures/portal_anon/khs_synthetic.html");

    fn test_profile() -> LoadedProfile {
        let toml_text = DEFAULT_PROFILE_TOML
            .replace(
                "[login]\nform_selector = \"\"",
                "[login]\nform_selector = \"form#login\"",
            )
            .replace("[schedule]\nurl = \"\"", "[schedule]\nurl = \"/jadwal\"")
            .replace(
                "table_selector = \"\"\nrow_selector = \"\"",
                "table_selector = \"table#jadwal\"\nrow_selector = \"tr\"",
            )
            .replace("day_col = 0", "day_col = 1")
            .replace("time_col = 0", "time_col = 2")
            .replace("course_col = 0", "course_col = 3")
            .replace("room_col = 0", "room_col = 4")
            .replace("lecturer_col = 0", "lecturer_col = 5");
        let mut loaded = import_profile_toml(&toml_text).expect("profil uji");
        loaded.profile.khs.table_selector = "table#khs".to_owned();
        loaded.profile.khs.code_col = 1;
        loaded.profile.khs.name_col = 2;
        loaded.profile.khs.sks_col = 3;
        loaded.profile.khs.grade_col = 4;
        loaded.profile.khs.ips_selector = "#ips".to_owned();
        loaded
    }

    #[test]
    fn property_html_parsers_never_panic() {
        let loaded = test_profile();
        let deep = "<div>".repeat(500);
        let cases = [
            "",
            "<table",
            "<table><tr><td>",
            "<table id=\"jadwal\"><tr><td>Senin</td></tr></table>",
            "<table id=\"khs\"><tr><td>x</td></tr></table>",
            "<html><body><script>alert(1)</script></body></html>",
            "<!-- hanya komentar -->",
            "\u{0}\u{1}\u{7F}",
            "&amp;&lt;&gt;&#x1F600;",
            deep.as_str(),
        ];
        for html in cases {
            let _ = parse_schedule(&loaded, html);
            let _ = parse_khs(&loaded, html);
            let _ = parse_krs(&loaded, html);
        }
    }

    #[test]
    fn pt03_default_profile_cannot_parse() {
        let loaded = LoadedProfile::builtin().expect("builtin");
        let err = parse_schedule(&loaded, SCHEDULE_HTML).expect_err("ditolak");
        assert!(matches!(err, PortalError::SelectorsNotVerified));
        assert!(parse_khs(&loaded, KHS_HTML).is_err());
        assert!(parse_krs(&loaded, KHS_HTML).is_err());
    }

    #[test]
    fn pt06_custom_profile_parses_synthetic_fixture() {
        let loaded = test_profile();
        let outcome = parse_schedule(&loaded, SCHEDULE_HTML).expect("jadwal");
        assert_eq!(outcome.items.len(), 2);
        assert_eq!(outcome.items[0].day, ScheduleDay::Senin);
        assert_eq!(outcome.items[0].start_minute, 480);
        assert_eq!(outcome.items[0].end_minute, 580);
        assert_eq!(outcome.items[0].course_name, "Matematika Contoh");
        assert_eq!(outcome.items[0].room.as_deref(), Some("Ruang A"));
        assert_eq!(outcome.items[0].lecturer.as_deref(), Some("Dosen Satu"));
        assert!(outcome.warnings.is_empty());

        let khs = parse_khs(&loaded, KHS_HTML).expect("khs");
        assert_eq!(khs.items.courses.len(), 2);
        assert_eq!(khs.items.courses[0].grade_letter, "B");
        assert!(khs.items.courses[0].recognized_grade);
        assert_eq!(khs.items.ips, Some(3.50));
    }

    #[test]
    fn pt07_missing_table_is_layout_changed() {
        let loaded = test_profile();
        let err = parse_schedule(&loaded, "<html><body><p>kosong</p></body></html>")
            .expect_err("harus LayoutChanged");
        assert!(matches!(err, PortalError::LayoutChanged { .. }));
    }

    #[test]
    fn bad_rows_are_warnings_without_data() {
        let loaded = test_profile();
        let html = r#"<html><body><table id="jadwal">
<tr><td>Hari Libur</td><td>08:00 - 09:40</td><td>Kelas</td><td>Ruang</td><td>Dosen</td></tr>
<tr><td>Senin</td><td>jam salah</td><td>Kelas</td><td>Ruang</td><td>Dosen</td></tr>
<tr><td>Senin</td><td>10:00 - 11:40</td><td>Kelas</td><td>Ruang</td><td>Dosen</td></tr>
</table></body></html>"#;
        let outcome = parse_schedule(&loaded, html).expect("parse");
        assert_eq!(outcome.items.len(), 1);
        assert_eq!(outcome.warnings.len(), 2);
    }

    #[test]
    fn sks_outside_range_is_rejected() {
        let loaded = test_profile();
        let html = r#"<html><body><table id="khs">
<tr><td>IF101</td><td>Algoritma</td><td>99</td><td>A</td></tr>
<tr><td>IF102</td><td>Struktur Data</td><td>3</td><td>T</td></tr>
</table></body></html>"#;
        let outcome = parse_khs(&loaded, html).expect("parse");
        assert_eq!(outcome.items.courses.len(), 1);
        assert!(!outcome.items.courses[0].recognized_grade);
        assert_eq!(outcome.warnings.len(), 2);
    }

    #[test]
    fn oversized_html_is_rejected() {
        let loaded = test_profile();
        let html = "x".repeat(MAX_HTML_BYTES + 1);
        assert!(parse_schedule(&loaded, &html).is_err());
    }

    #[test]
    fn login_page_detection_uses_profile() {
        let loaded = test_profile();
        assert!(is_login_page(
            &loaded,
            "<html><form id=\"login\"></form></html>"
        ));
        assert!(!is_login_page(&loaded, "<html><p>dashboard</p></html>"));
    }
}
