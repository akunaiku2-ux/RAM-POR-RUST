//! Sanitasi teks: normalisasi, deteksi OCR, dan penghapusan data pribadi.

use sha2::{Digest, Sha256};

/// Membersihkan teks: `U+F0B0` → `°`, whitespace dirapikan, karakter kontrol
/// (kecuali baris baru bila `keep_newlines`) dan karakter tak terlihat dibuang.
///
/// Bersifat idempoten: `clean(clean(x)) == clean(x)`.
#[must_use]
pub fn clean_text(input: &str, keep_newlines: bool) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_was_space = false;
    for ch in input.chars() {
        let mapped = match ch {
            '\u{f0b0}' => '°',
            '\u{00a0}' | '\u{2007}' | '\u{202f}' => ' ',
            '\u{feff}' | '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{2060}' => continue,
            '\r' => {
                if !keep_newlines {
                    ' '
                } else {
                    '\n'
                }
            }
            '\n' | '\t' => {
                if keep_newlines {
                    '\n'
                } else {
                    ' '
                }
            }
            other if other.is_control() => continue,
            other => other,
        };
        if keep_newlines && mapped == '\n' {
            while out.ends_with(' ') {
                out.pop();
            }
            if !out.ends_with('\n') && !out.is_empty() {
                out.push('\n');
            }
            last_was_space = true;
            continue;
        }
        if mapped == ' ' {
            if last_was_space || out.is_empty() {
                continue;
            }
            out.push(' ');
            last_was_space = true;
        } else {
            out.push(mapped);
            last_was_space = false;
        }
    }
    out.trim().to_owned()
}

/// Heuristik judul hasil OCR yang terpisah per huruf.
#[must_use]
pub fn looks_letter_spaced(title: &str) -> bool {
    let tokens: Vec<&str> = title.split_whitespace().collect();
    if tokens.len() < 6 {
        return false;
    }
    let singles = tokens
        .iter()
        .filter(|token| token.chars().count() == 1 && token.chars().all(char::is_alphabetic))
        .count();
    singles * 10 >= tokens.len() * 4
}

/// Varian FTS yang menggabungkan deret huruf tunggal (judul OCR).
#[must_use]
pub fn letter_spaced_variant(title: &str) -> Option<String> {
    if !looks_letter_spaced(title) {
        return None;
    }
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    for token in title.split_whitespace() {
        let is_single = token.chars().count() == 1 && token.chars().all(char::is_alphabetic);
        if is_single {
            current.push_str(token);
        } else {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            words.push(token.to_owned());
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    Some(clean_text(&words.join(" "), false))
}

/// Menghapus alamat surel dari teks apa pun.
#[must_use]
pub fn redact_emails(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes: Vec<char> = input.chars().collect();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index].is_alphanumeric() && (index == 0 || !is_local_email_char(bytes[index - 1]))
        {
            let mut end = index;
            while end < bytes.len() && is_email_char(bytes[end]) {
                end += 1;
            }
            let candidate: String = bytes[index..end].iter().collect();
            if is_email_like(&candidate) {
                out.push_str("[EMAIL]");
                index = end;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    out
}

fn is_local_email_char(ch: char) -> bool {
    ch.is_alphanumeric() || matches!(ch, '.' | '_' | '%' | '+' | '-')
}

fn is_email_char(ch: char) -> bool {
    ch.is_alphanumeric() || matches!(ch, '.' | '_' | '%' | '+' | '-' | '@')
}

fn is_email_like(candidate: &str) -> bool {
    let Some((local, domain)) = candidate.split_once('@') else {
        return false;
    };
    if local.is_empty() || domain.is_empty() || !domain.contains('.') {
        return false;
    }
    let Some(tld) = domain.rsplit('.').next() else {
        return false;
    };
    tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
}

fn has_long_digit_run(input: &str, min: usize, max: usize) -> bool {
    let mut run = 0;
    for ch in input.chars() {
        if ch.is_ascii_digit() {
            run += 1;
            if run >= min {
                return true;
            }
        } else {
            if (min..=max).contains(&run) {
                return true;
            }
            run = 0;
        }
    }
    (min..=max).contains(&run)
}

/// `display_name`: nama bersih tanpa NIM, email, atau penanda `Nim :`.
#[must_use]
pub fn display_name(raw: &str) -> String {
    let mut text = redact_emails(raw);
    let lower = text.to_ascii_lowercase();
    if let Some(position) = lower.find("nim") {
        let after = &text[position + 3..];
        let next = after.chars().next();
        if matches!(next, Some(':') | Some(' ') | Some('-'))
            || next.is_some_and(|character| character.is_ascii_digit())
        {
            text.truncate(position);
        }
    }
    let mut cleaned = clean_text(&text, false);
    cleaned = remove_standalone_digit_runs(&cleaned);
    cleaned
        .trim_matches(|c: char| matches!(c, ',' | ';' | '-' | ':'))
        .trim()
        .to_owned()
}

fn remove_standalone_digit_runs(input: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for token in input.split_whitespace() {
        if (9..=12).contains(&token.len()) && token.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if token.contains('@') {
            continue;
        }
        let digits = token.chars().filter(|c| c.is_ascii_digit()).count();
        if (9..=12).contains(&digits) && digits * 2 >= token.len() {
            continue;
        }
        out.push(token.to_owned());
    }
    out.join(" ")
}

/// Apakah teks memuat deret 9..=12 digit (kandidat NIM).
#[must_use]
pub fn contains_nim_candidate(input: &str) -> bool {
    has_long_digit_run(input, 9, 12)
}

/// `raw` yang aman dikirim ke FFI/ekspor: disensor bila memuat kandidat NIM.
#[must_use]
pub fn safe_raw(input: &str) -> String {
    if contains_nim_candidate(input) || redact_emails(input) != input {
        String::new()
    } else {
        input.to_owned()
    }
}

/// Tahun terbit dari `issued` lalu `date`, dibatasi `1960..=tahun_sekarang+1`.
#[must_use]
pub fn pub_year(issued: Option<&str>, date: Option<&str>, current_year: i32) -> Option<i32> {
    for candidate in [issued, date].into_iter().flatten() {
        let text = clean_text(candidate, false);
        let mut digits = String::new();
        for ch in text.chars() {
            if ch.is_ascii_digit() {
                digits.push(ch);
                if digits.len() == 4 {
                    break;
                }
            } else if !digits.is_empty() {
                break;
            }
        }
        if digits.len() == 4 {
            if let Ok(year) = digits.parse::<i32>() {
                if (1960..=current_year + 1).contains(&year) {
                    return Some(year);
                }
            }
        }
    }
    None
}

/// Hash pendek stabil (SHA-256, 12 heksadesimal) untuk kode yang tidak berpola.
#[must_use]
pub fn short_hash(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let digest = hasher.finalize();
    let mut hex = String::from("h_");
    for byte in digest.iter().take(6) {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}

/// Memisahkan token pada `:` dan `,` untuk kebutuhan pencocokan nama.
#[must_use]
pub fn normalize_tokens(input: &str) -> Vec<String> {
    input
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pa09_degree_sign_is_normalised() {
        let raw = "Kemiringan 45\u{f0b0}";
        assert_eq!(clean_text(raw, false), "Kemiringan 45°");
        assert_eq!(raw, "Kemiringan 45\u{f0b0}");
    }

    #[test]
    fn cleaning_is_idempotent() {
        for input in [
            "  dua   spasi \r\n baru ",
            "Judul\u{200b}dengan zero width",
            "\u{feff}BOM di awal",
            "tab\there",
            "a\u{00a0}b",
        ] {
            let once = clean_text(input, true);
            assert_eq!(once, clean_text(&once, true), "input: {input:?}");
        }
    }

    #[test]
    fn pa10_nim_is_stripped_from_display_name() {
        assert_eq!(
            display_name("Mahasiswa Contoh Nim : 000000000"),
            "Mahasiswa Contoh"
        );
        assert_eq!(
            display_name("Mahasiswa Contoh 000000000"),
            "Mahasiswa Contoh"
        );
        assert_eq!(display_name("Contoh, Mahasiswa"), "Contoh, Mahasiswa");
    }

    #[test]
    fn emails_are_redacted() {
        assert_eq!(
            redact_emails("hubungi contoh@example.invalid sekarang"),
            "hubungi [EMAIL] sekarang"
        );
        assert_eq!(redact_emails("a b c"), "a b c");
        assert!(safe_raw("contoh@example.invalid").is_empty());
        assert!(safe_raw("Nama 000000000").is_empty());
        assert_eq!(safe_raw("Nama Bersih"), "Nama Bersih");
    }

    #[test]
    fn ocr_spacing_is_detected() {
        assert!(looks_letter_spaced("J U D U L S K R I P S I"));
        assert!(!looks_letter_spaced("Judul Skripsi Biasa"));
        let variant = letter_spaced_variant("J U D U L S K R I P S I").expect("variant");
        assert!(variant.contains("JUDUL"));
    }

    #[test]
    fn pa08_partial_dates_are_parsed() {
        assert_eq!(pub_year(Some("2015"), None, 2026), Some(2015));
        assert_eq!(pub_year(Some("2021-08"), None, 2026), Some(2021));
        assert_eq!(pub_year(Some("2021-08-28"), None, 2026), Some(2021));
        assert_eq!(pub_year(None, Some("2018-01"), 2026), Some(2018));
        assert_eq!(pub_year(Some("1900"), None, 2026), None);
        assert_eq!(pub_year(Some("2099"), None, 2026), None);
        assert_eq!(pub_year(None, None, 2026), None);
    }

    #[test]
    fn short_hash_is_stable_and_prefixed() {
        let first = short_hash("Departemen Tanpa Kode");
        assert_eq!(first, short_hash("Departemen Tanpa Kode"));
        assert!(first.starts_with("h_"));
        assert_eq!(first.len(), 14);
    }

    #[test]
    fn control_characters_are_removed() {
        assert_eq!(clean_text("a\u{0000}b\u{0007}c", false), "abc");
    }
}
