# Matriks Kepatuhan AGENT-CORE

Audit mandiri terhadap **seluruh butir normatif** `docs/prompts/PROMPT-AGENT-CORE.md`
(BAB 3, 4, 5, 12, 13.3, 14, 15). Setiap baris menyebut **bukti yang dapat dijalankan ulang**,
bukan tanda centang kosong (CORE-HC-18). Tanggal audit: **2026-12-25**.
Rilis acuan: tag `core-ready-v1.1.0` (lihat `docs/final-report-core.md`).

## 1. Hard constraints `CORE-HC-01` … `CORE-HC-20`

| ID | Aturan | Status | Bukti (perintah / berkas / run) |
| :--- | :--- | :--- | :--- |
| HC-01 | Zero build lokal | ✅ | Seluruh `fmt`/`clippy`/`test`/`deny`/`ndk`/`bindgen` berjalan di Actions: run `51793397471` (fmt/clippy/test), `51791633464` (Android+Windows). Tidak ada artefak build di repo (`git ls-files \| grep -E 'target/\|\.so$\|\.apk$'` → kosong). |
| HC-02 | `metadataPrefix=rdf` dilarang | ✅ | Enum `MetadataPrefix` hanya `UketdDc`/`OaiDc` (`unimal-rama/src/client.rs:17`); `FORBIDDEN_RDF_PREFIX` dirakit runtime; gate CI `Enforce anti-conflict, no-rdf, TLS & safety rules`; tes `hv11_*` + `no_rdf_metadata_source_exists`; probe live `51793397514` **tidak** meminta `rdf` walau server menawarkannya. |
| HC-03 | Nol kredensial/data mahasiswa | ✅ | Fixture sintetis (`NIM 000000000`, `@example.invalid`, semua berkas berkomentar `SINTETIS`); pemindaian riwayat: hanya email pemilik repo + `rama.admin@unimal.ac.id` (publik dari `Identify`). Log probe hanya agregat (`docs/rama-live-check.md`). |
| HC-04 | Tanpa `workspace = true` | ✅ | `grep -rn "workspace = true" rust/crates` → **0**; gate CI baris 44 gagal bila muncul. |
| HC-05 | SQL 100% berparameter (`rusqlite >= 0.43.0`) | ✅ | `rusqlite 0.44.0` + `libsqlite3-sys 0.41.0` (SQLite ≥ 3.54.1) di `rust/Cargo.lock`; gate CI `Verify rusqlite >= 0.43.0`; tes `db01_sql_injection_is_neutralised`, `db02_fts_operators_are_neutralised`. Satu-satunya `format!` yang menyentuh SQL adalah `PRAGMA {name}` dengan nama dari konstanta internal `self_check` (`store.rs:146`) — tidak pernah dari masukan pengguna/XML. |
| HC-06 | `rustls` + `webpki-roots`, tanpa OpenSSL | ✅ | `unimal-net/src/tls.rs` satu-satunya pembuat `Client`; gate `Reject OpenSSL and native-tls` (`cargo tree -i openssl-sys` harus gagal); probe live `51793397514` melakukan handshake nyata ke `rama.unimal.ac.id` 200 OK. |
| HC-07 | Tanpa selektor Portal palsu | ✅ | `SelectorProfileStatus::UnverifiedDefault` sebagai bawaan; `can_parse()` menolak sebelum kirim kredensial; tes `pt03_*`, `pt05_import_never_escalates_to_verified`; gate `test_parse_portal_html` pada fixture sintetis. |
| HC-08 | Jeda sopan 1500 ms, min 1000 ms, token persisten | ✅ | `polite_delay_ms()` (min `1_000`) + `Settings::default().rama_delay_ms = 1500`; tes `hv05_rate_limit_waits_long_enough`, `polite_delay_has_floor`; kolom `active_resumption_token` + `token_expires_at_utc` (`sync_state.rs`), tes `db0x`/`hv06`. |
| HC-09 | HTTPS-first + peringatan HTTP eksplisit | ✅ | `TransportPolicy` + `portal_allow_insecure_http` bawaan `false`; **`PortalTransportReport { is_insecure_http, warning }` selalu dipancarkan** oleh `probe_portal_transport` dan `portal_login_and_sync` (FFI), tes `transport_report_always_carries_insecure_flag`, `summary_carries_insecure_http_flag`; tes `pt01_*` menolak HTTP tanpa izin. |
| HC-10 | Tanpa `unwrap`/`panic` pada masukan tak tepercaya | ✅ | Semua `lib.rs`: `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented)]` + `#![cfg_attr(test, allow(...))]`; pemindaian non-tes → **0** kemunculan; `catch_panic` di batas FFI (`ff01`). |
| HC-11 | Anti-XXE/bomb/path-traversal | ✅ | `OAI_BODY_LIMIT 20 MiB`, `PORTAL_HTML_LIMIT 5 MiB`, `ATTACHMENT_LIMIT 150 MiB`, `MAX_DEPTH 64`, DOCTYPE/entitas ditolak (`pa12`, `pa13`); `sanitize_filename` + `cache_relative_path` (`dl07`, `property_sanitize_filename_never_panics`). |
| HC-12 | Serverless, zero telemetry, allowlist host | ✅ | `HostAllowlist` hanya `rama.unimal.ac.id` / `portal.unimal.ac.id` (+`*.unimal.ac.id`); `grep -nE 'sentry\|segment\|amplitude\|posthog\|opentelemetry' rust/Cargo.lock` → 0; cookie/redirect divalidasi (`pt02`, `dl01_localhost_redirect_target_rejected`). |
| HC-13 | Anti-SSRF pada unduhan | ✅ | `validate_attachment_url` (skema https, allowlist, tolak IP/privat/port aneh) dipanggil ulang tiap redirect; tes `dl01_dl02_urls_are_validated`, `dl02_evil_domain_rejected`. |
| HC-14 | Tanpa dependensi GUI, tanpa sentuh `app-android/`/`windows/` | ✅ | `grep -nE 'gtk\|tauri\|egui\|windows-sys' rust/Cargo.lock` → 0; `git log --name-only` untuk branch ini tidak memuat `app-android/**`, `windows/**`, `AGENTS-UI.md`. |
| HC-15 | Zero stub | ✅ | `grep -rn 'todo!(\|unimplemented!(' rust/crates/*/src` → **0**; satu-satunya "belum" adalah `portal_selectors.toml` berstatus `UnverifiedDefault` yang memang diizinkan. |
| HC-16 | Tanpa bypass verifikasi TLS | ✅ | `grep -rn 'danger_accept' rust/` → **0**; gate CI baris 49. |
| HC-17 | Tanpa kehilangan data saat sync/migrasi | ✅ | Sinkron live dua sesi (run `51916951074`): `distinct_identifiers=200=total_records`, `duplicates=0`, resume token bertahan setelah engine ditutup; `page_mixture_counts_only_live_records` (baris = hidup + tombstone, penghitung indeks = hidup saja); `db03_upsert_keeps_bookmark`, `db04_migrations_are_idempotent`, `db05_checksum_mismatch_is_detected_without_data_loss`, `portal_store::purge_removes_everything_portal_related`; `portal_logout` tidak menghapus data (dokumentasi kontrak). |
| HC-18 | Tanpa klaim tanpa bukti | ✅ | Semua angka di laporan/matriks ini berasal dari Run ID, `llvm-readelf`, atau perintah yang tercantum. |
| HC-19 | `unsafe` hanya di modul FD + `SAFETY` + tes | ✅ | 8 crate `#![forbid(unsafe_code)]`; `unimal-ffi` 2 titik `unsafe` (`copy_attachment_to_fd`, `export_records_to_fd`), keduanya berkomentar `// SAFETY:` dan **diuji** oleh `ff04_fd_paths_write_and_reject_invalid_fd` (fd negatif, fd sah, lampiran hilang). |
| HC-20 | Tanpa rahasia di galat | ✅ | `RingLogger` + 4 aturan redaksi, tes `lg01_sensitive_values_are_redacted`, `lg02_all_rules_compiled`; `PortalError`/`UnimalError` memakai kode stabil (`E_*`) tanpa isi halaman/kredensial; `FfiError` tidak memuat masukan mentah. |

## 2. BAB 4.3 — verifikasi ulang fakta server (wajib di M0)

| Butir | Status | Bukti |
| :--- | :--- | :--- |
| `?verb=Identify` (versi, granularity, deletedRecord, earliestDatestamp) | ✅ **terverifikasi langsung** | `docs/rama-live-check.md`; run `51793397514` |
| `?verb=ListMetadataFormats` (`uketd_dc`, `oai_dc`) | ✅ | idem — `has_uketd_dc=true`, `has_oai_dc=true` |
| `?verb=ListSets` (pola hex) | ✅ | idem — 43/282 hex, contoh ter-decode `status=inpress` |
| `?verb=ListRecords&metadataPrefix=uketd_dc` (namespace, field, token) | ✅ | idem — 100 record, 379 lampiran berslot, token ada, 0 record dilewati |
| Dilarang meminta `rdf` | ✅ | Enum dua varian; log probe tanpa `rdf` |
| Respons nyata tidak disimpan mentah | ✅ | Log hanya agregat; fixture tetap sintetis |
| Perbedaan dengan 4.1 dicatat | ✅ | Tidak ada perbedaan; temuan tambahan `deletedRecord=persistent` dicatat di `docs/rama-live-check.md` |

## 3. BAB 12 — matriks pengujian

Rincian per crate pada run `51796375373` (`fmt=0 clippy=0 test=0`, **221 tes**):
`unimal-academic` 28, `unimal-core` 13, `unimal-db` 29, `unimal-ffi` 10, `unimal-model` 16,
`unimal-net` 13, `unimal-portal` 31, `unimal-rama` 81.

| Kelompok | Status | Cakupan bukti | Sumber |
| :--- | :--- | :--- | :--- |
| `SS` 01–07 | ✅ | tes `ss_*` + `property_decode_set_spec_never_panics` | `unimal-rama` |
| `PA` 01–16 | ✅ | `pa01`..`pa16` + `hostile_details_never_panic` | `unimal-rama` |
| `HV` 01–11 | ✅ | `hv01`..`hv11` | `unimal-rama` |
| `DL` 01–08 (termasuk pembatalan) | ✅ | `dl01`..`dl07` + `dl08_cancelled_before_start_sends_nothing`, `dl08_cancel_mid_body_stops_transfer` | `unimal-rama` |
| `EX` 01–03 | ✅ | `ex01`..`ex03` | `unimal-rama` |
| `DB` 01–06 (+ p95) | ✅ | `db01`..`db06`; p95 = **2.992 µs** (10.000 record) | `unimal-db` |
| `PT` 01–07 | ✅ | `pt01`..`pt07` + `property_html_parsers_never_panic` | `unimal-portal` |
| `AC` 01–09 | ✅ | `ac01`..`ac09` | `unimal-academic` |
| `LG` 01–02 | ✅ | `lg01`, `lg02` + `every_event_has_unique_code_and_terminal_flag` (12 kode event unik, 5 terminal) | `unimal-core` |
| `FF` 01–05 | ✅ | `ff01`..`ff04` (jalur `unsafe` FD) + `ff05_contract_method_names_are_exported` (nama method kontrak) | `unimal-ffi` |
| Uji sifat 12.4 | ✅ | 6 tes: | `property_decode_set_spec_never_panics`, `property_sanitize_filename_never_panics`, `property_build_fts_query_never_panics`, `property_html_parsers_never_panic`, `hostile_details_never_panic`, `transport_report_always_carries_insecure_flag` |
| Fuzzing `cargo-fuzz` | — | 0 | Opsional menurut 12.4; tidak dijalankan (jujur, bukan gate) |
| **Total** | ✅ | **221 tes lulus, 0 gagal, 0 diabaikan** | ringkasan `test result:` pada run `51796375373` |

## 4. BAB 13.3 — self-audit checklist

Seluruh 12 butir ✅; rincian bukti ada di `docs/security.md` §5 dan tabel HC di atas
(butir-butirnya identik). Temuan audit: 4 diperbaiki (S-1..S-4), 2 diterima & didokumentasikan (S-5, S-6),
masing-masing punya Issue `security`: #10 (S-1), #11 (S-2), #12 (S-3), #13 (S-4) — ditutup setelah perbaikan;
#14 (S-5), #15 (S-6) — terbuka sebagai risiko yang diterima.

## 5. BAB 14 — milestone & artefak

| Milestone | Status | Bukti |
| :--- | :--- | :--- |
| Step 0 (prompt verbatim, label, Status Board) | ✅ | `cmp` identik; `.gitattributes`; label `agent:core` dll; Issue #1 |
| M0 (dokumen, ADR 0001–0004, kontrak, scaffold, workflow, tag `core-contract-v0.1.0`) | ✅ | tag → `2196b6e` |
| M1 (model, db, rama) | ✅ | run `51791633315` |
| M2 (portal, academic) | ✅ | idem |
| M3 (core, ffi, bindgen, 16 KB) | ✅ | `51791633464`, `llvm-readelf` 4× `0x4000` |
| M4 (handoff) | ✅ | Tidak ada Issue `handoff:ui-to-core` (2026-12-25); kebutuhan lintas agen → Issue #6, #7 |
| M5 (audit keamanan + Issue per temuan) | ✅ | `docs/security.md`; Issue #10..#15 |
| M6 (tag `core-ready-v1.0.0`, Status Board, laporan) | ✅ | tag `core-ready-v1.0.0` → `990f172`; laporan `docs/final-report-core.md` |
| Paritas permukaan API (nama kontrak, enum JSON, kontrak event) | ✅ | ADR-0010; tes `ff05`; `docs/contracts/events-and-errors.md` dirombak |
| Rilis lanjutan v1.1.0 (paritas kontrak FFI, HC-09, HC-19, verifikasi live) | ✅ | tag `core-ready-v1.1.0` → `2a805da` |
| Rilis lanjutan v1.2.0 (alias nama kontrak, enum JSON, kontrak event lengkap) | ✅ | tag `core-ready-v1.2.0` (lihat laporan) |
| Rilis lanjutan v1.2.1 (verifikasi sinkron live end-to-end + fallback `oai_dc` nyata) | ✅ | tag `core-ready-v1.2.1` → `3a67415`; run `51916951074` (`exit=0`), `51917080591`; `docs/rama-live-check.md` |
| Rilis lanjutan v1.3.0 (statistik katalog nyata, ADR-0011) | ✅ | tag `core-ready-v1.3.0` → `5b16cc7`; tes `statistics_report_real_counts_not_cumulative` + `ff05`; run `51921516731` (223 tes) |
| Rilis lanjutan v1.3.1 (tes konkurensi baca-sambil-tulis + runbook) | ✅ | tag `core-ready-v1.3.1` → `20ea200`; PR #28 checks hijau |
| Rilis lanjutan v1.3.2 (diagnostik: `quick_check` + konsistensi FTS di `self_check`) | ✅ | tag `core-ready-v1.3.2` → `3c2ef1d`; tes `fts_drift_is_reported_as_failure`; 225 tes; `build-android` + `build-windows` (workflow AGENT-UI) ikut pass |
| Rilis lanjutan v1.4.0 (perbaikan indeks FTS: `reindex_rama_fts`) | ✅ | tag `core-ready-v1.4.0` → `b683b77`; tes `reindex_repairs_drifted_fts` + `ff05`; 226 tes; `build-android`/`build-windows` hijau |
| Rilis lanjutan v1.8.0 (drill-down pembimbing: `SearchFilters::advisor_name`) | ✅ | tag `core-ready-v1.8.0` → `04fe6f7`; tes `search_filters_by_advisor_name` + `ff05`; substring tanpa beda huruf besar/kecil |
| Rilis lanjutan v1.7.0 (pencarian dapat disaring per subjek: `SearchFilters::subject_code`) | ✅ | tag `core-ready-v1.7.0` → `8c6f14f`; tes `search_filters_by_subject_code` + `ff05`; `json_each` memastikan kunci = `code`, bukan label |
| Bukti live v1.5.0–v1.6.0 (set terbaca + filter set menyaring) | ✅ | run `51943183906`: 282 set ditulis = 282 dibaca; `Status = Published` → 95/95; fiktif → 0; `docs/rama-live-check.md` |
| Rilis lanjutan v1.6.0 (pencarian dapat disaring per set: `SearchFilters::set_spec`) | ✅ | tag `core-ready-v1.6.0` → `ebd88ee`; tes `search_filters_by_rama_set` + `ff05`; aditif murni (field JSON baru) |
| Rilis lanjutan v1.5.0 (set RAMA dapat dibaca: `list_rama_sets`) | ✅ | tag `core-ready-v1.5.0` → `ab0f9a4`; tes `list_rama_sets_returns_sorted_rows` + `ff05`; 227 tes; `build-android`/`build-windows` hijau |

## 6. BAB 15 — template dokumen wajib

| Dokumen | Status | Catatan |
| :--- | :--- | :--- |
| ADR 0001–0010 (format 15.1) | ✅ | Semua memuat Konteks/Opsi/Keputusan/Konsekuensi/Cara memverifikasi |
| Status Board (format 15.2) | ✅ | Issue #1, baris AGENT-CORE diperbarui |
| Issue handoff (format 15.3) | ✅ | #6, #7 (konteks/kebutuhan/contoh/dampak/kriteria) |
| `AGENTS-CORE.md`, `AGENTS.md`, `README.md`, `NOTICE-CORE.md`, `.gitignore` | ✅ | M0 |
| `docs/rama-schema.md`, `docs/portal-mapping.md`, `docs/contracts/*` (3), `docs/security.md`, `docs/core-audit.md`, `docs/final-report-core.md`, `docs/rama-live-check.md`, `docs/compliance-matrix.md` | ✅ | — |

## 7. Penyimpangan yang didokumentasikan (bukan pelanggaran diam-diam)

1. `android-actions/setup-android@v3` → `@v4` (ADR-0007) — v3 gagal total, gate 16 KB tak pernah jalan.
2. `[profile.release] strip = "symbols"` → `"debuginfo"` (ADR-0006) — wajib agar `uniffi-bindgen` membaca metadata.
3. `docs/rama-live-check.md` + `rust/crates/unimal-rama/examples/live_probe.rs` — tambahan di luar BAB 12
   untuk memenuhi BAB 4.3 dengan bukti langsung (bukan mock).
4. `futures`/streaming tidak dipakai: pembacaan badan memakai `Response::chunk()` bawaan reqwest, sehingga
   tidak ada dependensi baru untuk pembatalan unduhan (ADR-0009).
5. Beberapa method punya dua nama di FFI (nama kontrak + nama lama). Acuan tetap nama kontrak; alias
   dipertahankan agar pemakai v1.0/v1.1 tidak rusak (ADR-0010).
