//! `unimal-db` — SQLite (rusqlite 0.44, bundled, FTS5) untuk Unimal One.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]
#![cfg_attr(
    test,
    allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod error;
pub mod fts;
pub mod portal_store;
pub mod records;
pub mod settings;
pub mod store;
pub mod sync_state;

pub use error::DbError;
pub use fts::build_fts_query;
pub use store::{Database, MIGRATIONS, apply_pragmas, sqlite_version};

/// Versi SQLite minimum yang didukung (FTS5 + STRICT).
pub const MIN_SQLITE_VERSION: (u32, u32, u32) = (3, 54, 1);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_sqlite_is_new_enough() {
        let version = sqlite_version();
        let mut parts = version.split('.');
        let major: u32 = parts.next().unwrap_or("0").parse().unwrap_or(0);
        let minor: u32 = parts.next().unwrap_or("0").parse().unwrap_or(0);
        let patch: u32 = parts
            .next()
            .unwrap_or("0")
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap_or("0")
            .parse()
            .unwrap_or(0);
        assert!(
            (major, minor, patch) >= MIN_SQLITE_VERSION,
            "SQLite {version} terlalu lama"
        );
    }

    #[test]
    fn fts_query_builder_is_safe() {
        assert_eq!(
            build_fts_query("energi surya").as_deref(),
            Some("\"energi\"* \"surya\"*")
        );
        assert_eq!(
            build_fts_query("\"' OR 1=1 --").as_deref(),
            Some("\"OR\"* \"1\"* \"1\"*")
        );
        assert_eq!(build_fts_query("   ...   "), None);
    }
}
