//! Profil selektor CSS pluggable untuk Portal Akademik (CORE-HC-07).

use scraper::Selector;
use serde::{Deserialize, Serialize};
use unimal_model::SelectorProfileStatus;

use crate::error::PortalError;
use crate::transport::TransportPolicy;

/// Batas ukuran TOML impor.
pub const MAX_PROFILE_BYTES: usize = 64 * 1024;

/// Profil bawaan (selalu kosong, belum terverifikasi).
pub const DEFAULT_PROFILE_TOML: &str = include_str!("../portal_selectors.toml");

/// Selektor halaman login.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginSelectors {
    pub form_selector: String,
    pub username_input: String,
    pub password_input: String,
    pub csrf_hidden_input: String,
    pub submit_url: String,
    pub logged_in_marker: String,
}

/// Selektor tabel jadwal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduleSelectors {
    pub url: String,
    pub table_selector: String,
    pub row_selector: String,
    pub day_col: i64,
    pub time_col: i64,
    pub course_col: i64,
    pub room_col: i64,
    pub lecturer_col: i64,
}

/// Selektor tabel KRS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KrsSelectors {
    pub url: String,
    pub semester_label: String,
    pub table_selector: String,
    pub code_col: i64,
    pub name_col: i64,
    pub sks_col: i64,
    pub class_col: i64,
    pub status_col: i64,
}

/// Selektor tabel KHS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KhsSelectors {
    pub url: String,
    pub semester_selector: String,
    pub table_selector: String,
    pub code_col: i64,
    pub name_col: i64,
    pub sks_col: i64,
    pub grade_col: i64,
    pub ips_selector: String,
}

/// Selektor halaman transkrip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TranscriptSelectors {
    pub url: String,
    pub table_selector: String,
    pub ipk_selector: String,
    pub total_sks_selector: String,
}

/// Seluruh profil selektor Portal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortalSelectorProfile {
    pub schema_version: u32,
    pub verified: bool,
    pub login: LoginSelectors,
    pub schedule: ScheduleSelectors,
    pub krs: KrsSelectors,
    pub khs: KhsSelectors,
    pub transcript: TranscriptSelectors,
}

/// Asal profil selektor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileOrigin {
    BuiltIn,
    Imported,
}

/// Profil beserta status kejujurannya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedProfile {
    pub profile: PortalSelectorProfile,
    pub status: SelectorProfileStatus,
}

impl LoadedProfile {
    /// Profil bawaan: `verified = false` → tidak boleh dipakai mem-parse.
    pub fn builtin() -> Result<Self, PortalError> {
        let profile: PortalSelectorProfile =
            toml::from_str(DEFAULT_PROFILE_TOML).map_err(|err| PortalError::ProfileRejected {
                reason: format!("profil bawaan tidak valid: {err}"),
            })?;
        let status = if profile.verified {
            SelectorProfileStatus::Verified
        } else {
            SelectorProfileStatus::UnverifiedDefault
        };
        Ok(Self { profile, status })
    }

    /// Status impor: `verified = true` pada berkas impor **tidak** menaikkan status.
    #[must_use]
    pub fn imported_status() -> SelectorProfileStatus {
        SelectorProfileStatus::UserImported
    }
}

fn validate_selector(label: &str, value: &str) -> Result<(), PortalError> {
    if value.trim().is_empty() {
        return Ok(());
    }
    Selector::parse(value)
        .map(|_| ())
        .map_err(|_| PortalError::ProfileRejected {
            reason: format!("selektor {label} tidak dapat diparse"),
        })
}

fn validate_url_field(
    label: &str,
    value: &str,
    policy: &TransportPolicy,
) -> Result<(), PortalError> {
    if value.trim().is_empty() {
        return Ok(());
    }
    policy
        .validate(value)
        .map(|_| ())
        .map_err(|err| PortalError::ProfileRejected {
            reason: format!("{label}: {}", err.code()),
        })
}

fn validate_column(label: &str, value: i64) -> Result<(), PortalError> {
    if value < 0 {
        return Err(PortalError::ProfileRejected {
            reason: format!("kolom {label} tidak boleh negatif"),
        });
    }
    Ok(())
}

impl PortalSelectorProfile {
    /// Validasi isi profil (dipakai sebelum profil impor diterima).
    pub fn validate(&self) -> Result<(), PortalError> {
        if self.schema_version != 1 {
            return Err(PortalError::ProfileRejected {
                reason: format!("schema_version {} tidak didukung", self.schema_version),
            });
        }
        let policy = TransportPolicy::default();
        for (label, value) in [
            ("login.form_selector", &self.login.form_selector),
            ("login.username_input", &self.login.username_input),
            ("login.password_input", &self.login.password_input),
            ("login.csrf_hidden_input", &self.login.csrf_hidden_input),
            ("login.logged_in_marker", &self.login.logged_in_marker),
            ("schedule.table_selector", &self.schedule.table_selector),
            ("schedule.row_selector", &self.schedule.row_selector),
            ("krs.table_selector", &self.krs.table_selector),
            ("khs.table_selector", &self.khs.table_selector),
            ("khs.ips_selector", &self.khs.ips_selector),
            ("transcript.table_selector", &self.transcript.table_selector),
            ("transcript.ipk_selector", &self.transcript.ipk_selector),
            (
                "transcript.total_sks_selector",
                &self.transcript.total_sks_selector,
            ),
        ] {
            validate_selector(label, value)?;
        }
        for (label, value) in [
            ("login.submit_url", &self.login.submit_url),
            ("schedule.url", &self.schedule.url),
            ("krs.url", &self.krs.url),
            ("khs.url", &self.khs.url),
            ("transcript.url", &self.transcript.url),
        ] {
            validate_url_field(label, value, &policy)?;
        }
        for (label, value) in [
            ("schedule.day_col", self.schedule.day_col),
            ("schedule.time_col", self.schedule.time_col),
            ("schedule.course_col", self.schedule.course_col),
            ("schedule.room_col", self.schedule.room_col),
            ("schedule.lecturer_col", self.schedule.lecturer_col),
            ("krs.code_col", self.krs.code_col),
            ("krs.name_col", self.krs.name_col),
            ("krs.sks_col", self.krs.sks_col),
            ("krs.class_col", self.krs.class_col),
            ("krs.status_col", self.krs.status_col),
            ("khs.code_col", self.khs.code_col),
            ("khs.name_col", self.khs.name_col),
            ("khs.sks_col", self.khs.sks_col),
            ("khs.grade_col", self.khs.grade_col),
        ] {
            validate_column(label, value)?;
        }
        Ok(())
    }
}

/// Mengimpor profil selektor dari TOML pengguna (tanpa menaikkan status).
pub fn import_profile_toml(raw: &str) -> Result<LoadedProfile, PortalError> {
    if raw.len() > MAX_PROFILE_BYTES {
        return Err(PortalError::ProfileRejected {
            reason: format!("profil melebihi {MAX_PROFILE_BYTES} byte"),
        });
    }
    let profile: PortalSelectorProfile =
        toml::from_str(raw).map_err(|err| PortalError::ProfileRejected {
            reason: format!("TOML tidak valid: {err}"),
        })?;
    profile.validate()?;
    Ok(LoadedProfile {
        profile,
        status: LoadedProfile::imported_status(),
    })
}

/// Ringkasan tujuan URL untuk dikonfirmasi pengguna sebelum impor dipakai.
#[must_use]
pub fn destination_summary(profile: &PortalSelectorProfile) -> Vec<String> {
    let mut out = Vec::new();
    for value in [
        &profile.login.submit_url,
        &profile.schedule.url,
        &profile.krs.url,
        &profile.khs.url,
        &profile.transcript.url,
    ] {
        if !value.trim().is_empty() {
            out.push(TransportPolicy::default().resolve(value));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pt03_default_profile_is_unverified_and_empty() {
        let loaded = LoadedProfile::builtin().expect("profil bawaan");
        assert_eq!(loaded.status, SelectorProfileStatus::UnverifiedDefault);
        assert!(!loaded.status.can_parse());
        assert!(loaded.profile.login.form_selector.is_empty());
        assert!(loaded.profile.khs.table_selector.is_empty());
        assert_eq!(loaded.profile.schedule.day_col, 0);
    }

    #[test]
    fn pt04_foreign_submit_url_is_rejected() {
        let toml_text = DEFAULT_PROFILE_TOML.replace(
            "submit_url = \"\"",
            "submit_url = \"https://evil.example/steal\"",
        );
        let err = import_profile_toml(&toml_text).expect_err("harus ditolak");
        assert!(matches!(err, PortalError::ProfileRejected { .. }));
    }

    #[test]
    fn pt05_import_never_escalates_to_verified() {
        let toml_text = DEFAULT_PROFILE_TOML.replace("verified = false", "verified = true");
        let loaded = import_profile_toml(&toml_text).expect("impor");
        assert_eq!(loaded.status, SelectorProfileStatus::UserImported);
        assert_ne!(loaded.status, SelectorProfileStatus::Verified);
        assert_eq!(loaded.status.parser_mode(), "unverified_custom");
    }

    #[test]
    fn unknown_fields_are_rejected() {
        let toml_text = format!("{DEFAULT_PROFILE_TOML}\n[extra]\nfoo = 1\n");
        assert!(import_profile_toml(&toml_text).is_err());
    }

    #[test]
    fn oversized_profiles_are_rejected() {
        let huge = format!(
            "{DEFAULT_PROFILE_TOML}\n# {}",
            "x".repeat(MAX_PROFILE_BYTES)
        );
        assert!(import_profile_toml(&huge).is_err());
    }

    #[test]
    fn invalid_selectors_are_rejected() {
        let toml_text =
            DEFAULT_PROFILE_TOML.replace("table_selector = \"\"", "table_selector = \"table[\"");
        assert!(import_profile_toml(&toml_text).is_err());
    }

    #[test]
    fn destructive_selectors_are_not_special_cased() {
        // Selektor tetap hanya CSS; tidak ada eksekusi skrip.
        let toml_text =
            DEFAULT_PROFILE_TOML.replace("table_selector = \"\"", "table_selector = \"table#khs\"");
        let loaded = import_profile_toml(&toml_text).expect("impor");
        assert_eq!(loaded.profile.khs.table_selector, "table#khs");
        // Tujuan tidak diistimewakan: ringkasannya sama dengan profil bawaan.
        let builtin = LoadedProfile::builtin().expect("profil bawaan");
        assert_eq!(
            destination_summary(&loaded.profile),
            destination_summary(&builtin.profile)
        );
    }
}
