//! Ringkasan topik riset pembimbing dari data lokal (tanpa penilaian mutu).

use std::collections::BTreeMap;

use unimal_model::{AdvisorSummary, KeywordCount, LevelCount, RamaRecord, YearCount};

/// Gelar umum yang dibuang dari kunci pengelompokan.
const DEGREE_TOKENS: &[&str] = &[
    "dr", "ir", "prof", "st", "mt", "msc", "msi", "mkom", "phd", "s", "t", "m", "kom", "si",
];

/// Kata yang diabaikan saat mengekstrak kata kunci.
const STOPWORDS: &[&str] = &[
    "yang", "dan", "di", "pada", "terhadap", "untuk", "dengan", "dari", "studi", "kasus",
    "analisis", "pengaruh", "the", "of", "and", "in", "on", "a", "an", "study", "case",
];

/// Kunci pengelompokan dosen: huruf kecil, tanpa tanda baca, token terurut,
/// gelar umum dibuang.
#[must_use]
pub fn advisor_key(name: &str) -> String {
    let mut tokens: Vec<String> = crate::sanitize::normalize_tokens(name)
        .into_iter()
        .filter(|token| !DEGREE_TOKENS.contains(&token.as_str()))
        .collect();
    tokens.sort();
    tokens.dedup();
    tokens.join(" ")
}

fn keywords_of(title: &str) -> (Vec<String>, Vec<String>) {
    let tokens: Vec<String> = crate::sanitize::normalize_tokens(title)
        .into_iter()
        .filter(|token| token.len() > 3 && !STOPWORDS.contains(&token.as_str()))
        .collect();
    let unigrams = tokens.clone();
    let bigrams = tokens
        .windows(2)
        .map(|pair| format!("{} {}", pair[0], pair[1]))
        .collect();
    (unigrams, bigrams)
}

fn top_entries(map: BTreeMap<String, u32>, limit: usize) -> Vec<KeywordCount> {
    let mut entries: Vec<KeywordCount> = map
        .into_iter()
        .map(|(keyword, count)| KeywordCount { keyword, count })
        .collect();
    entries.sort_by(|a, b| b.count.cmp(&a.count).then(a.keyword.cmp(&b.keyword)));
    entries.truncate(limit);
    entries
}

/// Ringkasan per dosen pembimbing.
#[must_use]
pub fn summarize(records: &[RamaRecord], published_only: bool) -> Vec<AdvisorSummary> {
    struct Accumulator {
        display_names: Vec<String>,
        count: u32,
        keywords: BTreeMap<String, u32>,
        years: BTreeMap<i32, u32>,
        levels: BTreeMap<String, u32>,
    }

    let mut groups: BTreeMap<String, Accumulator> = BTreeMap::new();
    for record in records {
        if record.is_deleted {
            continue;
        }
        if published_only && !record.status.is_published() {
            continue;
        }
        let (unigrams, bigrams) = keywords_of(&record.title_clean);
        for advisor in &record.advisors {
            if advisor.display.trim().is_empty() {
                continue;
            }
            let key = advisor_key(&advisor.display);
            if key.is_empty() {
                continue;
            }
            let entry = groups.entry(key).or_insert_with(|| Accumulator {
                display_names: Vec::new(),
                count: 0,
                keywords: BTreeMap::new(),
                years: BTreeMap::new(),
                levels: BTreeMap::new(),
            });
            if !entry.display_names.contains(&advisor.display) {
                entry.display_names.push(advisor.display.clone());
            }
            entry.count += 1;
            for keyword in unigrams.iter().chain(bigrams.iter()) {
                *entry.keywords.entry(keyword.clone()).or_insert(0) += 1;
            }
            if let Some(year) = record.pub_year {
                *entry.years.entry(year).or_insert(0) += 1;
            }
            if let Some(level) = record.qualification_level {
                *entry.levels.entry(level.as_db().to_owned()).or_insert(0) += 1;
            }
        }
    }

    groups
        .into_iter()
        .map(|(advisor_key, accumulator)| {
            let mut per_year: Vec<YearCount> = accumulator
                .years
                .into_iter()
                .map(|(year, count)| YearCount { year, count })
                .collect();
            per_year.sort_by_key(|entry| entry.year);
            let mut per_level: Vec<LevelCount> = accumulator
                .levels
                .into_iter()
                .map(|(level, count)| LevelCount { level, count })
                .collect();
            per_level.sort_by(|a, b| a.level.cmp(&b.level));
            AdvisorSummary {
                advisor_key,
                display_names: accumulator.display_names,
                thesis_count: accumulator.count,
                top_keywords: top_entries(accumulator.keywords, 15),
                per_year,
                per_level,
                coverage_note: format!(
                    "Berdasarkan {} record yang sudah tersinkron di perangkat ini",
                    accumulator.count
                ),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use unimal_model::{PersonName, StatusCode};

    fn record(advisor: &str, title: &str, year: i32) -> RamaRecord {
        let mut record = RamaRecord::tombstone("oai::1", "2025-01-01T00:00:00Z");
        record.is_deleted = false;
        record.title_clean = title.to_owned();
        record.pub_year = Some(year);
        record.status = StatusCode::Published;
        record.advisors = vec![PersonName {
            raw: advisor.to_owned(),
            display: advisor.to_owned(),
        }];
        record
    }

    #[test]
    fn advisor_key_is_order_insensitive_and_drops_titles() {
        assert_eq!(
            advisor_key("Dr. Daud, Muhammad"),
            advisor_key("Muhammad Daud")
        );
        assert_eq!(
            advisor_key("Prof. Ir. Siti Aminah, M.T."),
            advisor_key("Siti Aminah")
        );
        assert!(advisor_key("!!!").is_empty());
    }

    #[test]
    fn summaries_group_and_count() {
        let records = vec![
            record("Daud, Muhammad", "Analisis Energi Surya di Aceh", 2023),
            record(
                "Muhammad Daud",
                "Pengaruh Energi Angin terhadap Tanaman",
                2024,
            ),
            record("Siti Aminah", "Studi Kasus Jaringan Sensor", 2024),
        ];
        let summaries = summarize(&records, true);
        assert_eq!(summaries.len(), 2);
        let daud = summaries
            .iter()
            .find(|summary| summary.thesis_count == 2)
            .expect("daud");
        assert_eq!(daud.display_names.len(), 2);
        assert!(
            daud.top_keywords
                .iter()
                .any(|entry| entry.keyword == "energi")
        );
        assert!(daud.coverage_note.contains("2 record"));
        assert!(daud.top_keywords.len() <= 15);
        assert_eq!(daud.per_year.len(), 2);
    }

    #[test]
    fn unpublished_records_can_be_excluded() {
        let mut records = vec![record("Daud, Muhammad", "Judul", 2024)];
        records[0].status = StatusCode::Unpublished;
        assert!(summarize(&records, true).is_empty());
        assert_eq!(summarize(&records, false).len(), 1);
    }

    #[test]
    fn stopwords_are_ignored() {
        let records = vec![record(
            "Daud",
            "analisis pengaruh studi kasus terhadap yang dan",
            2024,
        )];
        let summaries = summarize(&records, false);
        assert!(summaries[0].top_keywords.is_empty());
    }
}
