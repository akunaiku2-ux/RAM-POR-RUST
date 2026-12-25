//! Ekspor sitasi: RIS, BibTeX, dan CSV (aman formula injection).

use unimal_model::{ExportFormat, QualificationLevel, RamaRecord};

/// Batas jumlah record per ekspor.
pub const MAX_EXPORT_RECORDS: usize = 5_000;

fn csv_escape(value: &str) -> String {
    let safe = if value.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{value}")
    } else {
        value.to_owned()
    };
    if safe.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", safe.replace('"', "\"\""))
    } else {
        safe
    }
}

fn ris_safe(value: &str) -> String {
    value.replace(['\r', '\n'], " ").trim().to_owned()
}

fn bibtex_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\textbackslash{}"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '$' => out.push_str("\\$"),
            '&' => out.push_str("\\&"),
            '%' => out.push_str("\\%"),
            '#' => out.push_str("\\#"),
            '_' => out.push_str("\\_"),
            '^' => out.push_str("\\^{}"),
            '~' => out.push_str("\\~{}"),
            '\r' | '\n' => out.push(' '),
            other => out.push(other),
        }
    }
    out.trim().to_owned()
}

fn authors_joined(record: &RamaRecord, separator: &str) -> String {
    record
        .authors
        .iter()
        .map(|person| person.display.clone())
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>()
        .join(separator)
}

fn advisor_joined(record: &RamaRecord) -> String {
    record
        .advisors
        .iter()
        .map(|person| person.display.clone())
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>()
        .join("; ")
}

fn institution(record: &RamaRecord) -> String {
    "Universitas Malikussaleh".to_owned()
        + &record
            .prodi_name
            .as_deref()
            .map(|prodi| format!(", {prodi}"))
            .unwrap_or_default()
}

fn is_undergraduate(record: &RamaRecord) -> bool {
    matches!(
        record.qualification_level,
        Some(QualificationLevel::D3) | Some(QualificationLevel::S1)
    )
}

/// Ekspor ke RIS (CRLF, satu nilai per baris).
#[must_use]
pub fn to_ris(records: &[RamaRecord]) -> String {
    let mut out = String::new();
    for record in records.iter().filter(|record| !record.is_deleted) {
        out.push_str("TY  - THES\r\n");
        for author in &record.authors {
            if !author.display.is_empty() {
                out.push_str(&format!("AU  - {}\r\n", ris_safe(&author.display)));
            }
        }
        out.push_str(&format!("TI  - {}\r\n", ris_safe(&record.title_clean)));
        if let Some(year) = record.pub_year {
            out.push_str(&format!("PY  - {year}\r\n"));
        }
        out.push_str(&format!("PB  - {}\r\n", ris_safe(&institution(record))));
        if let Some(prodi) = &record.prodi_name {
            out.push_str(&format!("KW  - {}\r\n", ris_safe(prodi)));
            out.push_str(&format!("N1  - {}\r\n", ris_safe(prodi)));
        }
        if let Some(url) = &record.eprint_url {
            out.push_str(&format!("UR  - {}\r\n", ris_safe(url)));
        }
        out.push_str("ER  - \r\n");
    }
    out
}

/// Ekspor ke BibTeX.
#[must_use]
pub fn to_bibtex(records: &[RamaRecord]) -> String {
    let mut out = String::new();
    for record in records.iter().filter(|record| !record.is_deleted) {
        let year = record.pub_year.unwrap_or(0);
        let key = format!("unimal{}_{}", record.eprint_id.unwrap_or(0), year);
        let (entry, extra) = if is_undergraduate(record) {
            let how = if record.qualification_level == Some(QualificationLevel::D3) {
                "Tugas Akhir"
            } else {
                "Skripsi"
            };
            ("misc", format!("  howpublished = {{{how}}},\n"))
        } else {
            ("mastersthesis", String::new())
        };
        let entry = if record.qualification_level == Some(QualificationLevel::S3) {
            "phdthesis"
        } else {
            entry
        };
        out.push_str(&format!("@{entry}{{{key},\n"));
        out.push_str(&format!(
            "  author = {{{}}},\n",
            bibtex_escape(&authors_joined(record, " and "))
        ));
        out.push_str(&format!(
            "  title = {{{{{}}}}},\n",
            bibtex_escape(&record.title_clean)
        ));
        if let Some(year) = record.pub_year {
            out.push_str(&format!("  year = {{{year}}},\n"));
        }
        out.push_str(&format!(
            "  school = {{{}}},\n",
            bibtex_escape(&institution(record))
        ));
        out.push_str(&extra);
        if let Some(prodi) = &record.prodi_name {
            out.push_str(&format!("  note = {{{}}},\n", bibtex_escape(prodi)));
        }
        if let Some(url) = &record.eprint_url {
            out.push_str(&format!("  url = {{{}}},\n", bibtex_escape(url)));
        }
        out.push_str("}\n\n");
    }
    out
}

/// Ekspor ke CSV (RFC 4180 + BOM, formula injection dinetralkan).
#[must_use]
pub fn to_csv(records: &[RamaRecord]) -> String {
    let mut out = String::from("\u{feff}");
    out.push_str("oai_identifier,judul,penulis,pembimbing,prodi,jenjang,tahun,status,url\n");
    for record in records.iter().filter(|record| !record.is_deleted) {
        let row = [
            record.oai_identifier.clone(),
            record.title_clean.clone(),
            authors_joined(record, "; "),
            advisor_joined(record),
            record.prodi_name.clone().unwrap_or_default(),
            record
                .qualification_level
                .map(|level| level.as_db().to_owned())
                .unwrap_or_default(),
            record
                .pub_year
                .map(|year| year.to_string())
                .unwrap_or_default(),
            record.status.as_db().to_owned(),
            record.eprint_url.clone().unwrap_or_default(),
        ];
        let escaped: Vec<String> = row.iter().map(|cell| csv_escape(cell)).collect();
        out.push_str(&escaped.join(","));
        out.push('\n');
    }
    out
}

/// Ekspor sesuai format yang diminta.
pub fn export(records: &[RamaRecord], format: ExportFormat) -> Result<Vec<u8>, String> {
    if records.len() > MAX_EXPORT_RECORDS {
        return Err(format!("maksimal {MAX_EXPORT_RECORDS} record per ekspor"));
    }
    let text = match format {
        ExportFormat::Ris => to_ris(records),
        ExportFormat::BibTex => to_bibtex(records),
        ExportFormat::Csv => to_csv(records),
    };
    Ok(text.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use unimal_model::{PersonName, StatusCode};

    fn record(title: &str) -> RamaRecord {
        let mut record = RamaRecord::tombstone("oai::3", "2025-05-05T05:05:05Z");
        record.is_deleted = false;
        record.eprint_id = Some(3);
        record.title_clean = title.to_owned();
        record.pub_year = Some(2025);
        record.status = StatusCode::Published;
        record.qualification_level = Some(QualificationLevel::S2);
        record.prodi_name = Some("S2 Teknik Energi Terbarukan".to_owned());
        record.eprint_url = Some("https://rama.unimal.ac.id/id/eprint/3/".to_owned());
        record.authors = vec![PersonName {
            raw: String::new(),
            display: "Mahasiswa Contoh".to_owned(),
        }];
        record.advisors = vec![PersonName {
            raw: String::new(),
            display: "Dosen Satu".to_owned(),
        }];
        record
    }

    #[test]
    fn ex01_csv_formula_is_neutralised() {
        let out = to_csv(&[record("=HYPERLINK(\"http://evil\")")]);
        let line = out.lines().nth(1).expect("baris");
        assert!(line.contains("'=HYPERLINK"));
        assert!(out.starts_with('\u{feff}'));
    }

    #[test]
    fn ex02_bibtex_special_characters_are_escaped() {
        let out = to_bibtex(&[record("Energi & Lingkungan 100% #1 _uji_ {x} $y$")]);
        assert!(out.contains("\\&"));
        assert!(out.contains("\\%"));
        assert!(out.contains("\\#"));
        assert!(out.contains("\\_uji\\_"));
        assert!(out.contains("\\{x\\}"));
        assert!(out.contains("\\$y\\$"));
        assert!(out.contains("@mastersthesis{unimal3_2025,"));
    }

    #[test]
    fn ex03_ris_records_end_with_er() {
        let out = to_ris(&[record("Judul"), record("Judul Dua")]);
        assert_eq!(out.matches("ER  - \r\n").count(), 2);
        assert!(out.contains("\r\n"));
        assert!(out.starts_with("TY  - THES\r\n"));
    }

    #[test]
    fn undergraduate_uses_misc_with_howpublished() {
        let mut undergrad = record("Judul");
        undergrad.qualification_level = Some(QualificationLevel::S1);
        let out = to_bibtex(&[undergrad]);
        assert!(out.contains("@misc{"));
        assert!(out.contains("howpublished = {Skripsi}"));
    }

    #[test]
    fn deleted_records_are_not_exported() {
        let mut deleted = record("Terhapus");
        deleted.is_deleted = true;
        assert!(to_ris(&[deleted.clone()]).is_empty());
        assert!(!to_csv(&[deleted]).contains("Terhapus"));
    }

    #[test]
    fn csv_quotes_commas_and_quotes() {
        let out = to_csv(&[record("Judul, dengan \"kutip\"")]);
        assert!(out.contains("\"Judul, dengan \"\"kutip\"\"\""));
    }

    #[test]
    fn export_caps_record_count() {
        let records: Vec<RamaRecord> = (0..MAX_EXPORT_RECORDS + 1).map(|_| record("x")).collect();
        assert!(export(&records, ExportFormat::Csv).is_err());
    }
}
