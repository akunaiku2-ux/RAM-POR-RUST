# Diagnostik CI (auto-generated, jangan diedit manual)

- commit: d1bae30194b3c5c6f08ee3a1e1214931792dd81c
- waktu: 2026-12-25T12:00:30Z
- status: check=0 clippy=101 test=101

## Clippy (-D warnings)
```
error: this `if` statement can be collapsed
   --> crates/unimal-net/src/allowlist.rs:159:5
    |
159 | /     if let Some(port) = url.port() {
160 | |         if port != default_port {
161 | |             return Err(NetError::PortNotAllowed { port });
162 | |         }
163 | |     }
    | |_____^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
    = note: `-D clippy::collapsible-if` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::collapsible_if)]`
--
error: this `if` statement can be collapsed
   --> crates/unimal-net/src/allowlist.rs:171:5
    |
171 | /     if let Some(rest) = lower.strip_prefix("http://") {
172 | |         if rest.starts_with(RAMA_HOST) {
173 | |             return format!("https://{}", &raw["http://".len()..]);
174 | |         }
175 | |     }
    | |_____^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: could not compile `unimal-net` (lib) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `unimal-net` (lib test) due to 2 previous errors
    Checking unimal-db v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-db)
    Checking unimal-academic v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-academic)
error: variable does not need to be mutable
  --> crates/unimal-db/src/store.rs:82:13
   |
82 |         let mut db = Self {
   |             ----^^
   |             |
   |             help: remove this `mut`
   |
   = note: `-D unused-mut` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(unused_mut)]`

error: this `if` statement can be collapsed
   --> crates/unimal-db/src/records.rs:159:5
    |
159 | /     if let Some((stored_datestamp, _)) = &existing {
160 | |         if !datestamp_not_older(&record.datestamp_utc, stored_datestamp) {
161 | |             return Ok(false);
162 | |         }
163 | |     }
    | |_____^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
    = note: `-D clippy::collapsible-if` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::collapsible_if)]`
--
error: this `if` statement can be collapsed
  --> crates/unimal-db/src/settings.rs:50:5
   |
50 | /     if let Some(raw) = read_json(conn, KEY_RAMA_DELAY_MS)? {
51 | |         if let Ok(value) = serde_json::from_str::<u32>(&raw) {
52 | |             settings.rama_delay_ms = value;
53 | |         }
54 | |     }
   | |_____^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
   |
--
error: this `if` statement can be collapsed
  --> crates/unimal-db/src/settings.rs:55:5
   |
55 | /     if let Some(raw) = read_json(conn, KEY_DEFAULT_PUBLISHED_ONLY)? {
56 | |         if let Ok(value) = serde_json::from_str::<bool>(&raw) {
57 | |             settings.rama_default_published_only = value;
58 | |         }
59 | |     }
   | |_____^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
   |
--
error: this `if` statement can be collapsed
  --> crates/unimal-db/src/settings.rs:60:5
   |
60 | /     if let Some(raw) = read_json(conn, KEY_CACHE_QUOTA)? {
61 | |         if let Ok(value) = serde_json::from_str::<u64>(&raw) {
62 | |             settings.rama_pdf_cache_quota_bytes = value;
63 | |         }
64 | |     }
   | |_____^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
   |
--
error: this `if` statement can be collapsed
  --> crates/unimal-db/src/settings.rs:65:5
   |
65 | /     if let Some(raw) = read_json(conn, KEY_ALLOW_INSECURE)? {
66 | |         if let Ok(value) = serde_json::from_str::<bool>(&raw) {
67 | |             settings.portal_allow_insecure_http = value;
68 | |         }
69 | |     }
   | |_____^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
   |
--
error: this `if` statement can be collapsed
  --> crates/unimal-db/src/settings.rs:70:5
   |
70 | /     if let Some(raw) = read_json(conn, KEY_REMINDER_MINUTES)? {
71 | |         if let Ok(value) = serde_json::from_str::<u32>(&raw) {
72 | |             settings.class_reminder_minutes_before = value;
73 | |         }
74 | |     }
   | |_____^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
   |
--
error: this `if` statement can be collapsed
  --> crates/unimal-db/src/settings.rs:75:5
   |
75 | /     if let Some(raw) = read_json(conn, KEY_GPA_PRESET)? {
76 | |         if let Ok(value) = serde_json::from_str::<String>(&raw) {
77 | |             settings.gpa_scale_preset = value;
78 | |         }
79 | |     }
   | |_____^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
   |
--
error: this `if` statement can be collapsed
   --> crates/unimal-db/src/store.rs:172:5
    |
172 | /     if let Some((highest, _)) = applied.iter().max_by_key(|(version, _)| *version) {
173 | |         if *highest > supported_schema_version() {
174 | |             return Err(DbError::SchemaTooNew {
175 | |                 found: *highest,
...   |
179 | |     }
    | |_____^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
--
error: could not compile `unimal-db` (lib) due to 9 previous errors
error: could not compile `unimal-db` (lib test) due to 9 previous errors

error: this `if` statement can be collapsed
   --> crates/unimal-db/src/store.rs:172:5
    |
172 | /     if let Some((highest, _)) = applied.iter().max_by_key(|(version, _)| *version) {
173 | |         if *highest > supported_schema_version() {
174 | |             return Err(DbError::SchemaTooNew {
175 | |                 found: *highest,
...   |
179 | |     }
    | |_____^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
172 ~     if let Some((highest, _)) = applied.iter().max_by_key(|(version, _)| *version)
173 ~         && *highest > supported_schema_version() {
174 |             return Err(DbError::SchemaTooNew {
...
177 |             });
178 ~         }
    |

error: could not compile `unimal-db` (lib) due to 9 previous errors
error: could not compile `unimal-db` (lib test) due to 9 previous errors
```

## Test (ringkas)
```
test diff::tests::ac08_first_snapshot_has_no_events ... ok
test diff::tests::ac09_grade_change_produces_one_event ... ok
test diff::tests::new_course_produces_event_with_null_old_grade ... ok
test diff::tests::new_semester_is_treated_as_baseline_row ... ok
test diff::tests::removed_course_produces_nothing ... ok
test diff::tests::unchanged_grades_produce_nothing ... ok
test directory::tests::directory_has_expected_entries ... ok
test directory::tests::portal_is_documented_as_http_only ... ok
test gpa::tests::ac02_target_is_reachable ... ok
test gpa::tests::ac01_ips_vector ... ok
test gpa::tests::ac03_target_is_impossible ... ok
test gpa::tests::ac04_retake_best_grade ... ok
test gpa::tests::ac05_retake_all_attempts ... ok
test gpa::tests::already_safe_target_returns_zero ... ok
test gpa::tests::no_remaining_credits_is_an_error ... ok
test gpa::tests::passing_credits_respect_threshold ... ok
test gpa::tests::retake_last_grade_uses_latest_attempt ... ok
test gpa::tests::plus_minus_scale_differs ... ok
test gpa::tests::rounding_helpers ... ok
test schedule::tests::ac06_adjacent_classes_do_not_conflict ... ok
test gpa::tests::unknown_grades_are_excluded ... ok
test schedule::tests::ac07_friday_night_finds_monday_class ... ok
test schedule::tests::empty_schedule_is_safe ... ok
test schedule::tests::duplicates_are_merged_not_conflicting ... ok
test schedule::tests::ongoing_class_is_reported_separately ... ok
test schedule::tests::overlapping_classes_conflict ... ok
test schedule::tests::reminders_are_sorted_and_respect_lead_time ... ok
test schedule::tests::wib_helpers_are_consistent ... ok

test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/build/unimal-core/083301fe52d97762/out/unimal_core-083301fe52d97762)

running 10 tests
test events::tests::clear_removes_listeners ... ok
test events::tests::events_reach_every_listener ... ok
test events::tests::terminal_events_are_flagged ... ok
test events::tests::panicking_listener_does_not_break_others ... ok
test logger::tests::lg02_all_rules_compiled ... ok
test logger::tests::ring_buffer_is_bounded ... ok
test logger::tests::logging_redacts_before_storing ... ok
test logger::tests::lg01_sensitive_values_are_redacted ... ok
test selfcheck::tests::self_check_reports_names ... ok
test selfcheck::tests::all_checks_pass_without_network ... FAILED

failures:

---- selfcheck::tests::all_checks_pass_without_network stdout ----

thread 'selfcheck::tests::all_checks_pass_without_network' (5054) panicked at crates/unimal-core/src/selfcheck.rs:194:13:
gagal: pragmas (foreign_keys=, secure_delete=)


failures:
    selfcheck::tests::all_checks_pass_without_network

test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

error: test failed, to rerun pass `-p unimal-core --lib`
     Running unittests src/lib.rs (target/debug/build/unimal-db/fec021f809d6a662/out/unimal_db-fec021f809d6a662)

running 28 tests
test fts::tests::db01_sql_injection_is_neutralised ... ok
test fts::tests::db02_fts_operators_are_neutralised ... ok
test fts::tests::diacritics_and_unicode_survive ... ok
test fts::tests::tokens_are_capped_at_sixteen ... ok
test portal_store::tests::scenarios_crud ... ok
test portal_store::tests::grade_events_are_recorded_and_marked_read ... ok
test portal_store::tests::snapshots_round_trip_and_upsert ... ok
test portal_store::tests::purge_removes_everything_portal_related ... ok
test records::tests::bookmarks_are_listed ... ok
test records::tests::db03_upsert_keeps_bookmark ... ok
test records::tests::attachments_are_preserved_across_upserts ... ok
test records::tests::older_datestamp_is_ignored ... ok
test records::tests::deleted_record_is_tombstoned_and_removed_from_fts ... ok
test settings::tests::ranges_are_validated ... ok
test records::tests::search_finds_record_and_respects_filters ... ok
test store::tests::checksum_normalises_line_endings ... ok
test settings::tests::defaults_are_read_from_database ... ok
test settings::tests::saving_round_trips ... ok
test store::tests::db04_migrations_are_idempotent ... ok
test store::tests::db05_checksum_mismatch_is_detected_without_data_loss ... ok
test store::tests::pragmas_are_applied ... FAILED
test store::tests::schema_too_new_is_rejected ... ok
test sync_state::tests::defaults_are_present ... ok
test sync_state::tests::counters_accumulate ... ok
test tests::bundled_sqlite_is_new_enough ... ok
test tests::fts_query_builder_is_safe ... ok
test sync_state::tests::switching_prefix_clears_token_and_watermark ... ok
test records::tests::db06_bulk_insert_of_ten_thousand_records ... ok

failures:

---- store::tests::pragmas_are_applied stdout ----

thread 'store::tests::pragmas_are_applied' (5078) panicked at crates/unimal-db/src/store.rs:274:9:
assertion `left == right` failed
  left: None
 right: Some("1")
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    store::tests::pragmas_are_applied

test result: FAILED. 27 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.27s

error: test failed, to rerun pass `-p unimal-db --lib`
     Running unittests src/lib.rs (target/debug/build/unimal-ffi/3a09d86d093631e1/out/unimal_ffi-3a09d86d093631e1)

running 6 tests
test tests::ff01_panic_becomes_internal_error ... ok
test tests::invalid_inputs_are_rejected ... ok
test tests::events_are_forwarded_to_listener ... FAILED
test tests::gpa_and_schedule_round_trip_through_ffi ... ok
test tests::self_check_and_lifecycle_work_through_ffi ... FAILED
test tests::settings_are_exposed_as_json ... ok

failures:

---- tests::events_are_forwarded_to_listener stdout ----

thread 'tests::events_are_forwarded_to_listener' (5086) panicked at crates/unimal-ffi/src/lib.rs:738:9:
assertion `left == right` failed
  left: 0
 right: 1

---- tests::self_check_and_lifecycle_work_through_ffi stdout ----

thread 'tests::self_check_and_lifecycle_work_through_ffi' (5090) panicked at crates/unimal-ffi/src/lib.rs:710:9:
assertion failed: items.iter().all(|item| item.ok)


failures:
    tests::events_are_forwarded_to_listener
    tests::self_check_and_lifecycle_work_through_ffi

test result: FAILED. 4 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

error: test failed, to rerun pass `-p unimal-ffi --lib`
     Running unittests src/lib.rs (target/debug/build/unimal-model/3e894d0a4f157427/out/unimal_model-3e894d0a4f157427)

running 15 tests
test tests::no_rdf_metadata_source_exists ... ok
test tests::page_limit_is_clamped ... ok
test tests::grade_letter_parsing ... ok
test tests::schedule_day_variants ... ok
test tests::selector_status_never_escalates ... ok
test tests::json_roundtrip_of_record ... ok
test tests::status_code_roundtrip ... ok
test tests::unknown_qualification_maps_to_none ... ok
test timefmt::tests::future_check_uses_margin ... ok
test timefmt::tests::invalid_values_return_none ... ok
test timefmt::tests::parsing_round_trips ... ok
test timefmt::tests::epoch_formats_correctly ... ok
test timeparse::tests::formatting_is_zero_padded ... ok
test timeparse::tests::clock_variants_are_parsed ... ok
test timeparse::tests::ranges_require_positive_duration ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/build/unimal-net/8645ad840ffd5fa9/out/unimal_net-8645ad840ffd5fa9)

running 13 tests
test allowlist::tests::allows_exact_host_only ... ok
test allowlist::tests::dl02_evil_domain_rejected ... ok
test allowlist::tests::dl01_localhost_redirect_target_rejected ... ok
test allowlist::tests::http_rejected_without_consent ... ok
test allowlist::tests::private_ranges_are_blocked ... ok
test allowlist::tests::rama_scheme_is_upgraded ... ok
test allowlist::tests::suffix_matching_is_label_aware ... ok
test allowlist::tests::userinfo_and_custom_port_rejected ... ok
test limits::tests::declared_length_over_limit_is_rejected ... ok
test tests::tls_config_can_be_built_without_jni ... ok
test limits::tests::read_limited_stops_at_limit ... ok
test limits::tests::read_limited_accepts_under_limit ... ok
test tests::base_client_uses_embedded_roots ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/build/unimal-portal/804ec787b455ac01/out/unimal_portal-804ec787b455ac01)

running 30 tests
test http::tests::client_requires_no_network_to_build ... ok
test parser::tests::login_page_detection_uses_profile ... ok
test parser::tests::bad_rows_are_warnings_without_data ... ok
test parser::tests::pt03_default_profile_cannot_parse ... ok
test parser::tests::pt07_missing_table_is_layout_changed ... ok
test selectors::tests::destructive_selectors_are_not_special_cased ... FAILED
test parser::tests::sks_outside_range_is_rejected ... ok
test parser::tests::pt06_custom_profile_parses_synthetic_fixture ... ok
test selectors::tests::oversized_profiles_are_rejected ... ok
test selectors::tests::invalid_selectors_are_rejected ... ok
test selectors::tests::pt03_default_profile_is_unverified_and_empty ... ok
test selectors::tests::pt05_import_never_escalates_to_verified ... ok
test selectors::tests::pt04_foreign_submit_url_is_rejected ... ok
test session::tests::hidden_values_are_extracted ... ok
test selectors::tests::unknown_fields_are_rejected ... ok
test session::tests::data_pages_require_login ... ok
test session::tests::pt01_insecure_http_without_consent_sends_no_post ... ok
test session::tests::pt03_unverified_profile_sends_nothing ... ok
test parser::tests::oversized_html_is_rejected ... ok
test session::tests::invalid_credentials_trigger_cooldown_after_three_attempts ... ok
test transport::tests::http_only_without_tls_failure ... ok
test transport::tests::https_always_wins_even_with_consent ... ok
test transport::tests::https_is_preferred ... ok
test session::tests::successful_login_sets_session_and_drops_credentials ... ok
test transport::tests::pt01_insecure_http_requires_consent ... ok
test transport::tests::tls_failure_is_reported_explicitly ... ok
test transport::tests::pt02_other_hosts_are_rejected ... ok
test transport::tests::unreachable_is_reported ... ok
test snapshot::tests::schedule_round_trip ... ok
test snapshot::tests::khs_round_trip_and_purge ... ok

failures:

---- selectors::tests::destructive_selectors_are_not_special_cased stdout ----

thread 'selectors::tests::destructive_selectors_are_not_special_cased' (5131) panicked at crates/unimal-portal/src/selectors.rs:323:9:
assertion failed: !destination_summary(&loaded.profile).is_empty()
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    selectors::tests::destructive_selectors_are_not_special_cased

test result: FAILED. 29 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

error: test failed, to rerun pass `-p unimal-portal --lib`
     Running unittests src/lib.rs (target/debug/build/unimal-rama/73d28dc1da524501/out/unimal_rama-73d28dc1da524501)

running 74 tests
test advisors::tests::advisor_key_is_order_insensitive_and_drops_titles ... ok
test advisors::tests::unpublished_records_can_be_excluded ... ok
test advisors::tests::stopwords_are_ignored ... ok
test advisors::tests::summaries_group_and_count ... ok
test attachments::tests::extensions_are_normalised ... ok
test attachments::tests::dl07_hostile_file_names_are_neutralised ... ok
test attachments::tests::file_names_are_percent_decoded_once ... ok
test attachments::tests::hostile_names_never_panic ... ok
test attachments::tests::tiers_follow_categories ... ok
test attachments::tests::slots_are_parsed_from_both_patterns ... ok
test attachments::tests::long_names_are_truncated_with_extension ... ok
test attachments::tests::pa03_pa05_pa16_categories ... ok
test client::tests::backoff_grows_and_is_bounded ... ok
test client::tests::from_parameter_is_included_when_present ... ok
test client::tests::polite_delay_is_never_below_one_second ... ok
test downloader::tests::dl03_dl04_magic_bytes_are_verified ... ok
test client::tests::token_is_percent_encoded_exactly ... ok
test client::tests::hv11_requests_never_use_rdf ... ok
test downloader::tests::dl06_lru_prefers_oldest_and_spares_bookmarks ... ok
test downloader::tests::dl07_cache_paths_are_sanitised ... ok
test downloader::tests::dl01_dl02_urls_are_validated ... ok
test downloader::tests::files_under_quota_are_untouched ... ok
test export::tests::deleted_records_are_not_exported ... ok
test downloader::tests::plans_reject_unknown_types_and_bad_hosts ... ok
test export::tests::csv_quotes_commas_and_quotes ... ok
test export::tests::ex01_csv_formula_is_neutralised ... ok
test export::tests::ex02_bibtex_special_characters_are_escaped ... ok
test export::tests::ex03_ris_records_end_with_er ... ok
test downloader::tests::part_files_are_cleaned ... ok
test export::tests::undergraduate_uses_misc_with_howpublished ... ok
test export::tests::export_caps_record_count ... ok
test integration_tests::harvested_records_are_searchable ... ok
test integration_tests::hv01_two_pages_are_harvested_with_polite_delay ... ok
test integration_tests::hv02_token_with_encoded_equals_is_forwarded_verbatim ... ok
test integration_tests::hv04_no_records_match_completes_and_advances_watermark ... ok
test integration_tests::hv05_rate_limit_waits_long_enough ... FAILED
test integration_tests::hv03_bad_token_falls_back_and_retries_once ... ok
test integration_tests::hv06_cancellation_stops_immediately ... ok
test integration_tests::hv10_second_start_is_rejected ... ok
test integration_tests::hv08_quick_recent_never_advances_watermark_without_history ... ok
test integration_tests::hv07_resume_after_restart_continues_from_token ... ok
test integration_tests::hv09_repeated_token_is_a_loop ... ok
test integration_tests::hv11_harvest_requests_never_contain_rdf ... ok
test parser::tests::error_pages_report_codes ... ok
test parser::tests::entity_references_are_decoded ... ok
test parser::tests::language_field_is_ignored ... ok
test parser::tests::hostile_details_never_panic ... ok
test parser::tests::pa02_deleted_header_produces_tombstone ... FAILED
test parser::tests::pa01_s2_basic_record ... ok
test parser::tests::pa07_unpublished_status_is_stored ... ok
test parser::tests::pa04_no_attachments_is_metadata_only ... ok
test parser::tests::pa12_doctype_with_entities_is_rejected ... ok
test parser::tests::pa13_truncated_xml_is_an_error ... FAILED
test parser::tests::pa11_oai_dc_fallback_separates_url_from_citation ... ok
test parser::tests::pa14_html_page_is_unexpected_content ... ok
test parser::tests::pa03_pa05_attachment_categories_and_slots ... ok
test parser::tests::pa15_department_without_code_gets_stable_hash ... ok
test parser::tests::record_without_identifier_is_skipped_not_fatal ... ok
test sanitize::tests::cleaning_is_idempotent ... ok
test parser::tests::sets_page_is_parsed_with_hex_decoding ... ok
test parser::tests::unknown_entity_is_rejected ... ok
test sanitize::tests::control_characters_are_removed ... ok
test sanitize::tests::emails_are_redacted ... ok
test sanitize::tests::pa08_partial_dates_are_parsed ... ok
test sanitize::tests::ocr_spacing_is_detected ... ok
test sanitize::tests::pa09_degree_sign_is_normalised ... ok
test sanitize::tests::pa10_nim_is_stripped_from_display_name ... ok
test sanitize::tests::short_hash_is_stable_and_prefixed ... ok
test setspec::tests::driver_literal_is_preserved ... ok
test setspec::tests::hostile_input_never_panics ... ok
test setspec::tests::kinds_are_classified ... ok
test setspec::tests::ss_primary_decoding ... ok
test setspec::tests::ss_01_to_ss_07 ... ok
test setspec::tests::status_and_subjects_are_extracted ... ok

failures:

---- integration_tests::hv05_rate_limit_waits_long_enough stdout ----

thread 'integration_tests::hv05_rate_limit_waits_long_enough' (5190) panicked at crates/unimal-rama/src/lib.rs:151:14:
harvest berjalan: Net(RateLimited { retry_after_secs: Some(5) })
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- parser::tests::pa02_deleted_header_produces_tombstone stdout ----

thread 'parser::tests::pa02_deleted_header_produces_tombstone' (5202) panicked at crates/unimal-rama/src/parser.rs:859:9:
assertion failed: page.records[0].is_deleted

---- parser::tests::pa13_truncated_xml_is_an_error stdout ----

thread 'parser::tests::pa13_truncated_xml_is_an_error' (5208) panicked at crates/unimal-rama/src/parser.rs:928:70:
harus gagal: OaiPage { response_date: None, records: [], sets: [], token: None, token_expires_at: None, error_code: None, skipped_records: [] }


failures:
    integration_tests::hv05_rate_limit_waits_long_enough
    parser::tests::pa02_deleted_header_produces_tombstone
    parser::tests::pa13_truncated_xml_is_an_error

test result: FAILED. 71 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

error: test failed, to rerun pass `-p unimal-rama --lib`
   Doc-tests unimal_academic

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_core

--
error: 5 targets failed:
    `-p unimal-core --lib`
    `-p unimal-db --lib`
    `-p unimal-ffi --lib`
    `-p unimal-portal --lib`
    `-p unimal-rama --lib`
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: FAILED. 27 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.27s
test result: FAILED. 4 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: FAILED. 29 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: FAILED. 71 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Sisa error check
```
```

## Tail test
```
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_ffi

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_model

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_net

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_portal

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_rama

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 5 targets failed:
    `-p unimal-core --lib`
    `-p unimal-db --lib`
    `-p unimal-ffi --lib`
    `-p unimal-portal --lib`
    `-p unimal-rama --lib`
```
