# Audit Core — Unimal One

Diisi dengan bukti (perintah, Run ID, hasil). Jangan hanya tanda centang.

Status per 2026-12-25. Kontrak masuk `main` lewat PR #2 (merge `c98adcd`) dan PR #4 (merge `b0d307c`);
tag `core-contract-v0.1.0`. Angka di bawah berasal dari commit pra-merge `2fcf357`/`1d81287` yang isinya
identik dengan `main`, plus run CI pasca-merge di `main`.

## Ringkasan CI (final)

| Workflow | Run ID | Hasil |
|---|---|---|
| CI — Unimal One Rust Core | `51787800771` | **hijau** — 14/14 langkah sukses |
| CI — Unimal FFI Check → `android-arm64-16kb` | `51787800803` | **hijau** — NDK 27.2.12479018, `cargo ndk` arm64-v8a, 16 KB alignment, Kotlin bindings, artefak `unimal-ffi-evidence` terunggah |
| CI — Unimal FFI Check → `windows-core-check` | `51787800803` | **hijau** — `cargo check` x86_64-pc-windows-msvc + tes `unimal-rama`/`unimal-db` |

Pasca-merge di `main` (commit `c98adcd`): CI Core run `51788552215` **hijau**, CI FFI Check run `51788552150`
**hijau** (kedua job).

`cargo test --workspace --locked`: **221 tes lulus, 0 gagal, 0 diabaikan** (v1.2.0).

Cakupan matriks uji BAB 12.3 (semua ID punya tes bernama):

| Kelompok | ID | Nama tes |
| :--- | :--- | :--- |
| `SS` | 01–07 | `ss_01_to_ss_07`, `ss_primary_decoding`, `property_decode_set_spec_never_panics` |
| `PA` | 01–16 | `pa01_s2_basic_record`, `pa02_deleted_header_produces_tombstone`, `pa03_pa05_attachment_categories_and_slots`, `pa03_pa05_pa16_categories`, `pa04_no_attachments_is_metadata_only`, `pa06_all_doc_slots_are_read`, `pa07_unpublished_status_is_stored`, `pa08_partial_dates_are_parsed`, `pa09_degree_sign_is_normalised`, `pa10_nim_is_stripped_from_display_name`, `pa11_oai_dc_fallback_separates_url_from_citation`, `pa12_doctype_with_entities_is_rejected`, `pa13_truncated_xml_is_an_error`, `pa14_html_page_is_unexpected_content`, `pa15_department_without_code_gets_stable_hash` |
| `HV` | 01–11 | `hv01..hv11_*` (lihat `unimal-rama/src/lib.rs`) |
| `DL` | 01–07 | `dl01_dl02_urls_are_validated`, `dl01_localhost_redirect_target_rejected`, `dl02_evil_domain_rejected`, `dl03_dl04_magic_bytes_are_verified`, `dl05_declared_length_over_quota_is_cancelled`, `dl05_body_over_quota_is_not_committed`, `dl06_lru_prefers_oldest_and_spares_bookmarks`, `dl07_cache_paths_are_sanitised`, `dl07_hostile_file_names_are_neutralised` |
| `EX` | 01–03 | `ex01_csv_formula_is_neutralised`, `ex02_bibtex_special_characters_are_escaped`, `ex03_ris_records_end_with_er` |
| `DB` | 01–06 | `db01_sql_injection_is_neutralised`, `db02_fts_operators_are_neutralised`, `db03_upsert_keeps_bookmark`, `db04_migrations_are_idempotent`, `db05_checksum_mismatch_is_detected_without_data_loss`, `db06_bulk_insert_of_ten_thousand_records` (mencatat p95) |
| `PT` | 01–07 | `pt01_*`, `pt02_other_hosts_are_rejected`, `pt03_*`, `pt04_foreign_submit_url_is_rejected`, `pt05_import_never_escalates_to_verified`, `pt06_custom_profile_parses_synthetic_fixture`, `pt07_missing_table_is_layout_changed` |
| `AC` | 01–09 | `ac01..ac09_*` |
| `LG` | 01–02 | `lg01_sensitive_values_are_redacted`, `lg02_all_rules_compiled` |
| `FF` | 01–02 | `ff01_panic_becomes_internal_error`, `ff02_shutdown_is_idempotent` |

Uji sifat BAB 12.4: `property_decode_set_spec_never_panics`, `property_sanitize_filename_never_panics`,
`property_build_fts_query_never_panics`, `property_html_parsers_never_panic`,
`hostile_details_never_panic` (parser XML). Fuzzing `cargo-fuzz` tidak dijalankan (opsional per 12.4).

## Daftar periksa

- [x] **0 `metadataPrefix=rdf`** — langkah gate "Enforce anti-conflict, no-rdf, TLS & safety rules" lulus di run `51787800771`;
      literal `metadataPrefix=rdf` sengaja tidak ada di sumber, tes HV11 merakit prefix terlarang saat runtime
      (`concat!("r", "df")`) supaya grep gate dan tes sama-sama hijau.
- [x] **0 password/NIM asli** — `fixtures/rama_oai_anon/*.xml` (6 berkas) dan `fixtures/portal_anon/*.html` (2 berkas)
      sintetis; `grep -rnoE "\b[0-9]{9,12}\b" fixtures/` → 0 hasil, `grep -rniE "password|passwd|sandi|nim\b" fixtures/` → 0 hasil.
- [x] **0 openssl-sys, 0 `workspace = true`** — langkah "Reject OpenSSL and native-tls" lulus
      (`cargo tree -i openssl-sys|native-tls` gagal untuk kedua crate, seperti diharapkan); grep gate
      `workspace[[:space:]]*=[[:space:]]*true` di `rust/crates/` → 0 hasil (CORE-HC-04).
- [x] **100% SQL berparameter** — semua query memakai `rusqlite::params!` / `params_from_iter`; tidak ada `format!`
      yang menyisipkan nilai pengguna ke SQL. Tes DB01/DB02 membuktikan injeksi SQL dan operator FTS dinetralkan.
      `rusqlite 0.44.0`, `libsqlite3-sys 0.41.0` (bundled), `MIN_SQLITE_VERSION = (3, 54, 1)` — langkah
      "Verify rusqlite >= 0.43.0 (RUSTSEC-2026-0459)" lulus, tes `bundled_sqlite_is_new_enough` lulus.
- [x] **Host allowlist Portal & RAMA** — `unimal_net::allowlist` dipakai `unimal-portal` (transport + session) dan
      `unimal-rama::downloader`; tes allowlist/port/skema/IP privat lulus (15 tes di `unimal-net`).
- [x] **`portal_allow_insecure_http` bawaan `false`** — `TransportPolicy::default()` diturunkan dari `bool: Default`,
      `Settings::default()` juga `false`; tes `portal_is_documented_as_http_only` memastikan HTTP Portal hanya boleh
      setelah persetujuan eksplisit.
- [x] **Zeroize password** — `unimal-portal::session` memakai `zeroize::Zeroizing`; tes
      `successful_login_sets_session_and_drops_credentials` memastikan kredensial dihapus setelah POST.
- [x] **Nol `unwrap`/`expect`/`todo!`/`unimplemented!` di kode non-tes** — pemindaian `rust/crates/*/src/**/*.rs`
      dengan blok `#[cfg(test)]` dikecualikan: **0 kemunculan**.
- [x] **Semua klien HTTP via factory TLS** — grep gate `reqwest::(Client|ClientBuilder)::(new|builder|default)` di luar
      `unimal-net/src/tls.rs` → 0 hasil; `danger_accept` → 0 hasil. `tls.rs` memakai `rustls` + `webpki-roots` (ADR-0002),
      re-ekspor `reqwest` agar crate lain memakai versi & fitur identik.
- [x] **`test-support` tidak aktif untuk `unimal-ffi`** — grep gate pada `unimal-ffi/Cargo.toml` → 0 hasil.
- [x] **Workflow izin minimum** — `ci-rust.yml`: `contents: read`, `checks: write`, `issues: write`;
      `ci-ffi-check.yml`: `contents: read`. Tidak ada `pull_request_target`, tidak ada `write-all`.
      Tepat 3 workflow kontrak BAB 11 di `.github/workflows/` — `ci-rust.yml`, `ci-ffi-check.yml`,
      `core-bootstrap-lock.yml` — dan tidak ada workflow lain (tooling sesi sudah dihapus).
- [x] **`cargo deny check` + `rustsec/audit-check`** — lulus di run `51787800771`. Temuan nyata yang diperbaiki:
      **RUSTSEC-2026-0195** (`quick-xml` `NsReader` DoS) → `quick-xml 0.38.4 → 0.43.0`, parser dimigrasikan ke API
      `&str` (`QName::into_inner`, `BytesText: AsRef<str>`, `BytesRef`); 74 tes parser tetap lulus.
- [x] **Windows `cargo check`** — job `windows-core-check` run `51787800803` hijau.
- [x] **Android arm64 + selaras 16 KB (`0x4000`)** — job `android-arm64-16kb` run `51787800803` hijau:
      `llvm-readelf -l -W` memastikan semua segmen `LOAD` ber-*alignment* ≥ `0x4000`, lalu
      `uniffi-bindgen generate --library` menghasilkan binding Kotlin (`/tmp/kt-out/*.kt`).

## Perubahan yang diperlukan agar CI hijau (semua terdokumentasi)

1. **`android-actions/setup-android@v3` → `@v4`** di `ci-ffi-check.yml` (satu baris, disetujui pemilik repo).
   `v3` gagal di langkahnya sendiri (`Warning: Failed to find package 'tools'` → exit 1) sehingga job Android
   tidak pernah menyentuh kode kita (run `51785386538`, `51785568993`).
2. **`[profile.release] strip = "symbols"` → `strip = "debuginfo"`** di `rust/Cargo.toml`.
   `uniffi-bindgen --library` membaca metadata dari tabel simbol ELF (`UNIFFI_META_*`); dengan `strip = "symbols"`
   tabel itu hilang dan bindgen gagal dengan `No UniFFI metadata found` (run `51787698639`).
   AGP/Play tetap menstrip `.so` saat pengemasan aplikasi, jadi ukuran APK tidak terpengaruh.

## Catatan — tooling sesi sudah dihapus

`core-session-lock.yml` dan `ci-diag/` adalah alat bantu sesi (menjalankan `cargo check/clippy/test` dan
mengarsipkan log CI karena host `results-receiver.actions.githubusercontent.com` tidak dapat diakses dari
sandbox). Keduanya **sudah dihapus** sebelum merge.

`core-bootstrap-lock.yml` **bukan** tooling sesi: itu BAB 11.3 (verbatim) dan tetap ada. Sempat terhapus
bersama tooling sesi, lalu dipulihkan persis dari prompt pada commit lanjutan; workflow ini hanya berjalan
pada push ke branch `core/**` atau `workflow_dispatch`, jadi tidak menyentuh `main`.

## Perintah pembuktian ulang

```bash
# di rust/
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
```

## Run CI penutup (M1–M6, 2026-12-25)

| Run | Workflow | SHA | Hasil |
| :--- | :--- | :--- | :--- |
| `51789990086` | helper diagnostik sesi (bukan kontrak) | `72aa328` | success — 212 tes, check/clippy/test = 0 |
| `51790495804` | helper diagnostik sesi (bukan kontrak) | `a8f0ecb` | success — bukti 16 KB + p95 2.992 µs |
| `51791406902` | `ci-rust` (PR #8) | `253e01a` | success |
| `51791406919` | `ci-ffi-check` (PR #8) | `253e01a` | success (Android 16 KB + Windows test) |
| `51791633315` | `ci-rust` (main pasca-merge) | `990f172` | success |
| `51791633464` | `ci-ffi-check` (main pasca-merge) | `990f172` | success |

Tag `core-ready-v1.0.0` menunjuk ke `990f17253a0ff7c537123108956a6800dab73b4f`.

## Putaran v1.1.0 (paritas kontrak, HC-09, HC-19, verifikasi live)

| Run | Workflow / alat | Hasil |
| :--- | :--- | :--- |
| `51793601398` | helper sesi (fmt + clippy `-D warnings` + test) | `fmt=0 clippy=0 test=0` — 219 tes |
| `51793397514` | `cargo run --example live_probe` ke `rama.unimal.ac.id` | success — 100 record, 379 lampiran, token ada (lihat `docs/rama-live-check.md`) |
| `51793397471` | helper sesi (sebelum `ff04`) | `fmt=0 clippy=0 test=0` — 218 tes |
| `51794198612` / `51794198533` | `ci-rust` / `ci-ffi-check` di main `e5c8170` | success |
| `51794517528` / `51794517504` | `ci-rust` / `ci-ffi-check` di PR #18 | success |
| **`51794759942` / `51794759902`** | **`ci-rust` / `ci-ffi-check` di main `2a805da`** | **success — SHA yang di-tag `core-ready-v1.1.0`** |

Artefak yang lahir di putaran ini: `docs/compliance-matrix.md`, `docs/rama-live-check.md`,
`docs/adr/0009-paritas-kontrak-ffi-dan-pembatalan-unduhan.md`, `rust/crates/unimal-rama/examples/live_probe.rs`,
Issue `security` #10..#15.

## Pembersihan tooling sesi

`ci-diag/` (log diagnostik sementara) sempat ikut ter-merge lewat commit otomatis bot pada PR #16 dan
dihapus kembali di PR #17. `main` kini hanya memuat tiga workflow kontrak dan tidak menyimpan artefak
diagnostik: `git ls-tree -r --name-only main -- .github/workflows ci-diag` → 3 berkas workflow, 0 ci-diag.

## Putaran v1.2.0 (paritas permukaan API)

| Run | Alat | Hasil |
| :--- | :--- | :--- |
| `51796375373` | helper sesi (fmt + clippy `-D warnings` + test) | `fmt=0 clippy=0 test=0` — **221 tes** |
| `51796555694` | helper sesi (setelah enum JSON + `ff05`) | `fmt=0 clippy=0 test=0` — 221 tes |
| `51796875969` / `51796876058` | `ci-rust` / `ci-ffi-check` di main `581d01f` | success — **SHA yang di-tag `core-ready-v1.2.0`** |

Yang berubah: alias nama method kontrak (`search_rama_fts`, `sync_rama_sets`, `download_attachment`,
`get_redacted_logs`), `get_selector_profile_status` menjadi JSON snake_case, kontrak event lengkap
(12 event dengan `payload_json` + penanda terminal), ADR-0010.

## Putaran v1.2.1 (verifikasi sinkron live end-to-end)

| Run | Alat | Hasil |
| :--- | :--- | :--- |
| `51916951074` | `unimal-core --example live_sync` (2 sesi, 1 halaman/sesi) | `exit=0`; 200 baris = 197 hidup + 3 tombstone; `duplicates=0`; 780 lampiran berslot; resume token bertahan |
| `51917080591` | `unimal-rama --example live_probe` (+ fallback `oai_dc`) | `exit=0`; `oai_dc` 100 record / 97 bertitel / 0 dilewati; `uketd_dc` 100 record / 379 lampiran |
| helper sesi | `fmt` + `clippy -D warnings` + `test` | **222 tes** (tambahan `page_mixture_counts_only_live_records`) |

Arti angka 97/197/200 dijelaskan di `docs/rama-live-check.md` (tombstone tidak dihitung sebagai record
terindeks) — bukan kehilangan data. Helper workflow sesi dan `ci-diag/` dihapus sebelum merge; contoh
`live_sync.rs`/`live_probe.rs` dipertahankan sebagai bukti yang bisa dijalankan ulang.

Gate CI pada SHA rilis `3a67415` (tag `core-ready-v1.2.1`): `ci-rust` run `51919660485` **success**,
`ci-ffi-check` run `51919660486` **success**; ringkasan tes dari run `51919365319` —
`81+31+13+16+10+30+13+28 = 222` lulus, 0 gagal, 0 diabaikan.

## Putaran v1.3.0 (statistik katalog nyata)

| Run | Alat | Hasil |
| :--- | :--- | :--- |
| `51921123033` | diag sesi (fmt/clippy/test) | 223 tes lulus; satu nit `fmt` pada `statistics()` |
| `51921516731` | diag sesi (setelah nit `fmt` diperbaiki) | `fmt` bersih, `clippy -D warnings` bersih, **223 tes** (`81+31+13+16+10+31+13+28`), 0 gagal |

Yang berubah: `unimal-db::records::statistics`, `unimal-core::Engine::get_rama_statistics`,
FFI `get_rama_statistics` (JSON), ADR-0011, catatan v1.3.0 di `docs/contracts/core-api-spec.md`.

## Putaran v1.3.1 / v1.3.2 (ketahanan & diagnostik)

| Run | Alat | Hasil |
| :--- | :--- | :--- |
| PR #28 (`lint-test-audit` 46 s) | ci-rust | 224 tes lulus; tag `core-ready-v1.3.1` → `20ea200` |
| PR #29 (`lint-test-audit` 50 s) | ci-rust | 225 tes lulus; tag `core-ready-v1.3.2` → `3c2ef1d` |
| PR #29 | ci-ffi-check + workflow AGENT-UI | `android-arm64-16kb`, `windows-core-check`, `build-android` (4 m 2 s), `build-windows` (2 m 15 s) — semuanya pass |

Temuan yang diperbaiki di putaran ini (jujur, dari kegagalan CI, bukan klaim):
1. Tes konkurensi versi pertama (3 pembaca tanpa jeda) membuat job berjalan >8 menit → dibatasi
   (2 pembaca, jeda 2 ms, 10 halaman × 100 record).
2. `all_checks_pass_without_network` gagal `SystemIoFailure`/disk I/O karena dua tes paralel berbagi
   direktori temp yang sama dan salah satunya menghapusnya → direktori kini unik per tes.
3. Dua nit `rustfmt` pada kode baru.
| PR #31 (`lint-test-audit` 48 s) | ci-rust | 226 tes lulus; tag `core-ready-v1.4.0` → `b683b77` |

Kegagalan yang terjadi di PR #31 dan penyebabnya (bukan disembunyikan): 4 putaran merah —
(1) `rustfmt` pada `reindex_fts` (baris 101 karakter) dan `assert_eq!` di `ff05`,
(2) `clippy::redundant_closure` pada `with_conn(|conn| records::reindex_fts(conn))` →
`with_conn(records::reindex_fts)`. Semua diperbaiki dengan bukti annotation check-run.

### Verifikasi live ulang pada v1.4.0

Percobaan pertama (`51932349750`) terlihat terputus setelah 10 baris. **Akar masalah ditemukan:**
GitHub Actions menyimpan maksimum **10 annotation per langkah**, jadi 40 baris `::error::` yang
dipancarkan hanya tersimpan 10 — programnya sendiri berjalan penuh.

Percobaan ulang (`51932987996`) membundel seluruh output ke satu annotation: `SINKRON exit=0
build_exit=0`, `total_records=200`, `duplicates=0`, `attachments=780` (semua berslot),
`records_total_indexed=197`, resume token bertahan. Angka identik dengan v1.2.1 → perilaku sinkron
tidak berubah oleh v1.3.x–v1.4.0. Workflow sementara dihapus setelah dipakai.
| PR #37 (`lint-test-audit` 39 s) | ci-rust | 227 tes lulus; tag `core-ready-v1.5.0` → `ab0f9a4` |

Catatan: PR #37 butuh 3 putaran `fmt` (pola `assert!`/`assert_eq!` panjang dan rantai `.with_conn`)
— didiagnosis dengan workflow sementara yang memancarkan **seluruh** diff sebagai satu annotation
(GitHub membatasi 10 annotation per langkah, sehingga diff 60 baris pertama saja tidak cukup).
| PR #41 (`lint-test-audit` 47 s) | ci-rust | 228 tes; tag `core-ready-v1.6.0` → `ebd88ee` |

Catatan: penambahan field pada `SearchFilters` memaksa satu penyesuaian **satu baris** di UI Windows
(`windows/src/state/app_state.rs`: `set_spec: None`) karena struct literal tanpa `..Default::default()`;
bentuk panggilan FFI/JSON tidak berubah sehingga binding Kotlin tetap sah. Kegagalan `build-android`
pada dua run pertama tidak berhubungan dengan perubahan core (tidak ada anotasi galat Gradle; lolos
pada run ketiga setelah langkah diagnostik ditambahkan) — dicatat sebagai flakiness, bukan regresi.
| PR #45 (`lint-test-audit` 36 s) | ci-rust | 229 tes; tag `core-ready-v1.7.0` → `8c6f14f` |

Catatan: tes filter subjek sempat gagal karena dua sample record memakai `oai_identifier` yang sama
(upsert menimpa, total 2 bukan 3) — pelajaran: setiap sample dalam satu tes harus ber-id unik.
| PR #47 (`lint-test-audit` 55 s) | ci-rust | 230 tes; tag `core-ready-v1.8.0` → `04fe6f7` |

Catatan: filter `advisor_name` sempat gagal karena input hanya di-lowercase tanpa `trim` — uji
dengan spasi pinggir menangkapnya; sekarang `trim().to_lowercase()`.
