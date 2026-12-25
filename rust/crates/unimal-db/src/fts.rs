//! Penyusunan query FTS5 yang aman terhadap input pengguna.

/// Mengubah input pengguna menjadi token berkutip. `None` bila tidak ada token.
///
/// `format!` di sini hanya menyusun **nilai parameter**, bukan SQL.
#[must_use]
pub fn build_fts_query(input: &str) -> Option<String> {
    let tokens: Vec<String> = input
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .take(16)
        .map(|token| format!("\"{token}\"*"))
        .collect();
    (!tokens.is_empty()).then(|| tokens.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db01_sql_injection_is_neutralised() {
        let query = build_fts_query("' OR 1=1 --").expect("query");
        assert!(!query.contains('\''));
        assert!(query.starts_with('"'));
    }

    #[test]
    fn db02_fts_operators_are_neutralised() {
        let query = build_fts_query("NEAR( * \"").expect("query");
        assert_eq!(query, "\"NEAR\"*");
        let empty = build_fts_query("\"*()");
        assert_eq!(empty, None);
    }

    #[test]
    fn tokens_are_capped_at_sixteen() {
        let input = (0..40)
            .map(|i| format!("t{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        let query = build_fts_query(&input).expect("query");
        assert_eq!(query.matches('"').count(), 32);
    }

    #[test]
    fn diacritics_and_unicode_survive() {
        let query = build_fts_query("Énergi Surya").expect("query");
        assert!(query.contains("Énergi"));
    }
}
