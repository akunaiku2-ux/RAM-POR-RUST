//! Ring logger di memori dengan penyensoran sebelum entri masuk buffer.

use std::collections::VecDeque;
use std::sync::{LazyLock, Mutex};

const RULES: &[(&str, &str)] = &[
    (
        r"(?i)(set-cookie|cookie|authorization)\s*[:=]\s*[^\r\n]+",
        "$1: [DISENSOR]",
    ),
    (
        r"(?i)(password|passwd|pwd|csrf[\w-]*|token|phpsessid|resumptiontoken)=[^&\s;]+",
        "$1=[DISENSOR]",
    ),
    (r"[\w.+-]+@[\w-]+(\.[\w-]+)+", "[EMAIL]"),
    (r"\b\d{9,12}\b", "[NOMOR]"),
];

static COMPILED: LazyLock<Vec<(regex::Regex, &str)>> = LazyLock::new(|| {
    RULES
        .iter()
        .filter_map(|(pattern, replacement)| {
            regex::Regex::new(pattern)
                .ok()
                .map(|regex| (regex, *replacement))
        })
        .collect()
});

/// Menyensor data pribadi dari teks yang akan dicatat.
#[must_use]
pub fn redact(input: &str) -> String {
    COMPILED
        .iter()
        .fold(input.to_owned(), |accumulator, (regex, replacement)| {
            regex.replace_all(&accumulator, *replacement).into_owned()
        })
}

/// Jumlah aturan yang berhasil dikompilasi (harus sama dengan `RULES.len()`).
#[must_use]
pub fn compiled_rule_count() -> usize {
    COMPILED.len()
}

/// Jumlah aturan yang dideklarasikan.
#[must_use]
pub fn declared_rule_count() -> usize {
    RULES.len()
}

/// Buffer log melingkar di memori.
#[derive(Debug)]
pub struct RingLogger {
    capacity: usize,
    entries: Mutex<VecDeque<String>>,
}

impl RingLogger {
    /// Membuat logger dengan kapasitas tertentu (minimal 1).
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            entries: Mutex::new(VecDeque::new()),
        }
    }

    /// Mencatat satu baris setelah disensor.
    pub fn log(&self, level: &str, message: &str) {
        let line = format!("[{level}] {}", redact(message));
        let Ok(mut entries) = self.entries.lock() else {
            return;
        };
        if entries.len() == self.capacity {
            entries.pop_front();
        }
        entries.push_back(line);
    }

    /// Salinan seluruh entri.
    #[must_use]
    pub fn snapshot(&self) -> Vec<String> {
        self.entries
            .lock()
            .map(|entries| entries.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Menghapus seluruh entri.
    pub fn clear(&self) {
        if let Ok(mut entries) = self.entries.lock() {
            entries.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lg01_sensitive_values_are_redacted() {
        let cases = [
            ("NIM 000123456789 terdaftar", "[NOMOR]"),
            ("password=rahasia123", "[DISENSOR]"),
            ("Cookie: PHPSESSID=abc", "[DISENSOR]"),
            ("email contoh@example.invalid", "[EMAIL]"),
            ("csrf_token=xyz", "[DISENSOR]"),
            ("resumptionToken=abc%3D1", "[DISENSOR]"),
        ];
        for (input, expected) in cases {
            let output = redact(input);
            assert!(output.contains(expected), "input {input} → {output}");
            assert!(!output.contains("rahasia123"));
            assert!(!output.contains("000123456789"));
            assert!(!output.contains("contoh@example.invalid"));
        }
    }

    #[test]
    fn lg02_all_rules_compiled() {
        assert_eq!(compiled_rule_count(), declared_rule_count());
    }

    #[test]
    fn ring_buffer_is_bounded() {
        let logger = RingLogger::new(2);
        logger.log("INFO", "satu");
        logger.log("INFO", "dua");
        logger.log("INFO", "tiga");
        let entries = logger.snapshot();
        assert_eq!(entries.len(), 2);
        assert!(entries[1].contains("tiga"));
        logger.clear();
        assert!(logger.snapshot().is_empty());
    }

    #[test]
    fn logging_redacts_before_storing() {
        let logger = RingLogger::new(4);
        logger.log(
            "WARN",
            "Login gagal untuk 000111222333 dengan password=hunter2",
        );
        let entries = logger.snapshot();
        assert!(!entries[0].contains("000111222333"));
        assert!(!entries[0].contains("hunter2"));
    }
}
