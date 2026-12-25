//! Kategorisasi lampiran dan sanitasi nama berkas.

use percent_encoding::percent_decode_str;
use unimal_model::{AttachmentCategory, AttachmentTier};

/// Nama berkas cadangan Windows yang harus diberi awalan `_`.
const WINDOWS_RESERVED: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Mengambil `doc_slot` dari pola `/id/eprint/<id>/<slot>/<file>` atau `/<id>/<slot>/<file>`.
#[must_use]
pub fn parse_doc_slot(url: &str) -> Option<u32> {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if segments.len() < 3 {
        return None;
    }
    let slot = segments[segments.len() - 2];
    if !slot.chars().all(|c| c.is_ascii_digit()) || slot.is_empty() {
        return None;
    }
    slot.parse::<u32>().ok()
}

/// Komponen nama berkas terakhir dari URL (sudah di-percent-decode satu kali).
#[must_use]
pub fn file_name_from_url(url: &str) -> String {
    let without_query = url.split(['?', '#']).next().unwrap_or(url);
    let last = without_query
        .rsplit('/')
        .find(|s| !s.is_empty())
        .unwrap_or("");
    let decoded = percent_decode_str(last).decode_utf8_lossy();
    sanitize_filename(&decoded)
}

/// Sanitasi nama berkas: buang jalur, karakter terlarang, nama cadangan Windows,
/// dan batasi panjang 120 byte dengan ekstensi dipertahankan.
#[must_use]
pub fn sanitize_filename(raw: &str) -> String {
    let last = raw
        .rsplit(['/', '\\'])
        .find(|part| !part.is_empty())
        .unwrap_or("");
    let mut cleaned = String::with_capacity(last.len());
    for ch in last.chars() {
        if ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '|' | '?' | '*') {
            cleaned.push('_');
        } else {
            cleaned.push(ch);
        }
    }
    let mut cleaned = cleaned.replace("..", "_");
    while cleaned.ends_with('.') || cleaned.ends_with(' ') {
        cleaned.pop();
    }
    let trimmed = cleaned.trim_start_matches(['.', ' ']);
    cleaned = trimmed.to_owned();
    if cleaned.is_empty() {
        return "lampiran".to_owned();
    }

    let (stem, extension) = split_extension(&cleaned);
    let lower_stem = stem.to_ascii_lowercase();
    let stem = if WINDOWS_RESERVED.contains(&lower_stem.as_str()) {
        format!("_{stem}")
    } else {
        stem.to_owned()
    };

    let mut result = if extension.is_empty() {
        stem.clone()
    } else {
        format!("{stem}.{extension}")
    };
    if result.len() > 120 {
        let keep_extension = if extension.is_empty() {
            String::new()
        } else {
            format!(".{extension}")
        };
        let budget = 120_usize.saturating_sub(keep_extension.len());
        let mut truncated = String::new();
        for ch in stem.chars() {
            if truncated.len() + ch.len_utf8() > budget {
                break;
            }
            truncated.push(ch);
        }
        result = format!("{truncated}{keep_extension}");
    }
    if result.is_empty() {
        "lampiran".to_owned()
    } else {
        result
    }
}

fn split_extension(name: &str) -> (&str, &str) {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem, ext),
        _ => (name, ""),
    }
}

/// Ekstensi ternormalisasi: `pdf` | `docx` | `doc` | `other`.
#[must_use]
pub fn extension_of(name: &str) -> String {
    let (_, ext) = split_extension(name);
    match ext.to_ascii_lowercase().as_str() {
        "pdf" => "pdf".to_owned(),
        "docx" => "docx".to_owned(),
        "doc" => "doc".to_owned(),
        _ => "other".to_owned(),
    }
}

fn normalized_label(file_name: &str) -> String {
    let (stem, _) = split_extension(file_name);
    let lowered = stem.to_ascii_lowercase();
    lowered
        .replace(['_', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn contains_word_sequence(haystack: &str, needle: &str) -> bool {
    haystack
        .split(" ")
        .collect::<Vec<_>>()
        .windows(needle.split(' ').count())
        .any(|window| window.join(" ") == needle)
}

/// Klasifikasi lampiran menurut urutan uji pada §7.3.
#[must_use]
pub fn classify(file_name: &str) -> AttachmentCategory {
    let label = normalized_label(file_name);
    let has = |needle: &str| label.contains(needle);

    if has("panduan") || has("petunjuk") || has("pedoman") {
        return AttachmentCategory::Guide;
    }
    if has("daftar pustaka") || has("pustaka") || has("referensi") || has("bibliografi") {
        return AttachmentCategory::References;
    }
    if has("abstrak") || has("abstrack") || has("abstract") {
        return AttachmentCategory::Abstract;
    }
    if contains_word_sequence(&label, "bab i")
        || contains_word_sequence(&label, "bab 1")
        || contains_word_sequence(&label, "bab l")
    {
        return AttachmentCategory::Chapter1;
    }
    if has("cover") || has("sampul") {
        return AttachmentCategory::Cover;
    }
    if has("full") || has("skripsi final") || has("tesis final") || has("lengkap") {
        return AttachmentCategory::FullText;
    }
    AttachmentCategory::Other
}

/// Menentukan kelengkapan teks penuh dari kumpulan lampiran.
#[must_use]
pub fn tier_of(categories: &[AttachmentCategory]) -> AttachmentTier {
    let has_full_pdf = categories.contains(&AttachmentCategory::FullText);
    if has_full_pdf {
        AttachmentTier::FullPdf
    } else if categories.is_empty() {
        AttachmentTier::MetadataOnly
    } else {
        AttachmentTier::Partial
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn property_sanitize_filename_never_panics() {
        let long = "a".repeat(1_000);
        let cases = [
            "",
            "/",
            ".",
            "..",
            "../../CON.pdf",
            "..\\..\\CON.pdf",
            "C:\\Windows\\system32\\evil.pdf",
            "\\?\\C:\\x.pdf",
            " name .pdf ",
            "con.txt",
            "CON",
            "lpt9.docx",
            "\u{0}\u{7F}<:>|\"*?",
            "😀.pdf",
            "_",
            "-",
            "file.tar.gz",
            long.as_str(),
        ];
        for case in cases {
            let name = sanitize_filename(case);
            assert!(!name.is_empty(), "nama kosong untuk {case:?}");
            assert!(!name.contains('/'), "garis miring tersisa: {name:?}");
            assert!(!name.contains('\\'), "backslash tersisa: {name:?}");
            assert!(!name.contains(".."), "traversal tersisa: {name:?}");
            assert!(
                name.chars().all(|ch| !ch.is_control()),
                "karakter kontrol tersisa: {name:?}"
            );
            assert!(name.len() <= 120, "melebihi 120 byte: {}", name.len());
        }
        assert_eq!(sanitize_filename("../../CON.pdf"), "_CON.pdf");
        assert_eq!(sanitize_filename("con.txt"), "_con.txt");
    }

    #[test]
    fn slots_are_parsed_from_both_patterns() {
        assert_eq!(
            parse_doc_slot("https://rama.unimal.ac.id/id/eprint/3/1/cover.pdf"),
            Some(1)
        );
        assert_eq!(
            parse_doc_slot("https://rama.unimal.ac.id/98/3/BAB%20I.docx"),
            Some(3)
        );
        assert_eq!(
            parse_doc_slot("https://rama.unimal.ac.id/id/eprint/3/"),
            None
        );
        assert_eq!(parse_doc_slot("https://rama.unimal.ac.id/a/b/c"), None);
    }

    #[test]
    fn file_names_are_percent_decoded_once() {
        assert_eq!(
            file_name_from_url("https://rama.unimal.ac.id/id/eprint/80/1/Skripsi%20final.pdf"),
            "Skripsi final.pdf"
        );
        assert_eq!(
            file_name_from_url("https://rama.unimal.ac.id/x/a%2520b.pdf"),
            "a%20b.pdf"
        );
    }

    #[test]
    fn dl07_hostile_file_names_are_neutralised() {
        let sanitized = sanitize_filename("..\\..\\CON.pdf");
        assert!(!sanitized.contains(".."));
        assert!(!sanitized.contains('/'));
        assert!(!sanitized.contains('\\'));
        assert!(sanitized.starts_with("_CON"));
        assert_eq!(sanitize_filename("../../etc/passwd"), "passwd");
        assert_eq!(sanitize_filename("   "), "lampiran");
        assert_eq!(
            sanitize_filename("nama:dengan*karakter?.pdf"),
            "nama_dengan_karakter_.pdf"
        );
    }

    #[test]
    fn long_names_are_truncated_with_extension() {
        let long = format!("{}.pdf", "a".repeat(300));
        let sanitized = sanitize_filename(&long);
        assert!(sanitized.len() <= 120);
        assert!(sanitized.ends_with(".pdf"));
    }

    #[test]
    fn extensions_are_normalised() {
        assert_eq!(extension_of("cover.PDF"), "pdf");
        assert_eq!(extension_of("bab i.docx"), "docx");
        assert_eq!(extension_of("lama.doc"), "doc");
        assert_eq!(extension_of("gambar.png"), "other");
        assert_eq!(extension_of("tanpaekstensi"), "other");
    }

    #[test]
    fn pa03_pa05_pa16_categories() {
        assert_eq!(classify("BAB I.docx"), AttachmentCategory::Chapter1);
        assert_eq!(classify("bab ii.pdf"), AttachmentCategory::Other);
        assert_eq!(classify("bab iii.pdf"), AttachmentCategory::Other);
        assert_eq!(classify("cover.pdf"), AttachmentCategory::Cover);
        assert_eq!(classify("Skripsi final.pdf"), AttachmentCategory::FullText);
        assert_eq!(
            classify("daftar pustaka skripsi final.pdf"),
            AttachmentCategory::References
        );
        assert_eq!(classify("abstrak.pdf"), AttachmentCategory::Abstract);
        assert_eq!(classify("panduan unggah.pdf"), AttachmentCategory::Guide);
        assert_eq!(classify("lampiran lain.pdf"), AttachmentCategory::Other);
    }

    #[test]
    fn tiers_follow_categories() {
        assert_eq!(tier_of(&[]), AttachmentTier::MetadataOnly);
        assert_eq!(
            tier_of(&[AttachmentCategory::Chapter1]),
            AttachmentTier::Partial
        );
        assert_eq!(
            tier_of(&[AttachmentCategory::Chapter1, AttachmentCategory::FullText]),
            AttachmentTier::FullPdf
        );
    }

    #[test]
    fn hostile_names_never_panic() {
        for raw in [
            "",
            ".",
            "..",
            "\\\\",
            "CON",
            "con.txt",
            "𝔘𝔫𝔦.pdf",
            "a\tb.pdf",
        ] {
            let sanitized = sanitize_filename(raw);
            assert!(!sanitized.is_empty());
            assert!(!sanitized.contains('\t'));
        }
    }
}
