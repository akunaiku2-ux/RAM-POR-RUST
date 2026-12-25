# Keamanan & Privasi — Unimal One Core (v1.0)

Dokumen ini adalah hasil **self-audit BAB 13** untuk `agent:core`. Setiap klaim menunjuk bukti
(tes, berkas, atau langkah CI). Diperbarui 2026-12-25.

## 1. Prinsip dasar

1. **Serverless.** NIM, password, KRS, dan KHS tidak pernah melewati server perantara. Semua data
   akademik berada di perangkat pengguna (`unimal.sqlite3`).
2. **Zero credential proxy.** Core hanya mengirim kredensial langsung ke host Portal kampus setelah
   pengguna memberi izin eksplisit; tidak ada penyimpanan password.
3. **Zero fake data.** Profil selektor Portal bawaan kosong (`UnverifiedDefault`) dan tidak bisa
   mem-parse apa pun sampai pengguna memasukkan profil terverifikasi sendiri.
4. **Default menolak.** HTTP polos, host di luar allowlist, port non-standar, IP literal, dan alamat
   privat semuanya ditolak secara bawaan.

## 2. Aset yang dilindungi

| Aset | Lokasi | Dampak bila bocor |
| :--- | :--- | :--- |
| Password Portal | RAM, sementara (`Zeroizing`) | Pengambilalihan akun akademik |
| Cookie sesi Portal | RAM, per sesi | Akses KRS/KHS atas nama mahasiswa |
| Data akademik (KHS, KRS, IPS/IPK) | `unimal.sqlite3` di perangkat | Privasi akademik |
| Integritas database | `unimal.sqlite3` + `schema_migrations` | Data korup/dipalsukan |
| Perangkat pengguna | sandbox OS | — |
| Beban server kampus | RAMA OAI-PMH & Portal | Pemblokiran IP kampus |

## 3. Model ancaman (BAB 13.2) — mitigasi, bukti, sisa risiko

| ID | Ancaman | Mitigasi di kode | Bukti | Sisa risiko |
| :--- | :--- | :--- | :--- | :--- |
| T-01 | Penyadapan Wi-Fi pada HTTP Portal | `TransportPolicy` menolak HTTP kecuali `portal_allow_insecure_http=true`; `Settings` bawaan `false`; **flag `is_insecure_http` + `warning` selalu dipancarkan** pada probe & ringkasan sinkronisasi | tes `pt01_insecure_http_without_consent_sends_no_post`, `pt01_insecure_http_requires_consent`, `transport_report_always_carries_insecure_flag`, `summary_carries_insecure_http_flag` | **Tinggi** bila pengguna menyetujui HTTP polos |
| T-02 | Sertifikat palsu / MITM | `rustls` + `webpki-roots`; tidak ada `danger_accept_invalid_certs`; redirect dibatasi `Policy::custom` | `unimal-net/src/tls.rs`, gate CI `danger_accept` | CA publik terkompromi; **tanpa certificate pinning** |
| T-03 | Profil selektor jahat | `submit_url` wajib satu origin terverifikasi; allowlist host Portal; import tidak pernah menaikkan status | tes `pt04_foreign_submit_url_is_rejected`, `pt05_import_never_escalates_to_verified` | Penipuan sosial (pengguna menempel profil sendiri) |
| T-04 | Metadata berisi URL jahat | `validate_attachment_url` (allowlist `rama.unimal.ac.id`, skema https, tolak IP/privat/port aneh) | `dl01_dl02_urls_are_validated`, `dl01_localhost_redirect_target_rejected`, `dl02_evil_domain_rejected` | — |
| T-05 | XML/HTML bomb | `OAI_BODY_LIMIT` 20 MiB, `PORTAL_HTML_LIMIT` 5 MiB, `MAX_DEPTH` 64, teks elemen 256 KiB, DOCTYPE/entitas ditolak | `pa12_doctype_with_entities_is_rejected`, `pa13_truncated_xml_is_an_error`, `limits` | Kerentanan pustaka (lihat §7, RUSTSEC-2026-0195) |
| T-06 | Path traversal nama berkas | `sanitize_filename` + `cache_relative_path` (id/slot/nama), nama Windows reserved di-escape | `dl07_cache_paths_are_sanitised`, `dl07_hostile_file_names_are_neutralised`, `property_sanitize_filename_never_panics` | — |
| T-07 | PDF/DOCX berbahaya | Magic bytes diverifikasi, berkas tidak pernah dieksekusi core, tulis atomik `.part` | `dl03_dl04_magic_bytes_are_verified`, `dl05_*` | Celah aplikasi pembuka pihak ketiga |
| T-08 | Injeksi SQL/FTS | Semua query `rusqlite::params!`; token FTS di-quote, operator dibuang | `db01_sql_injection_is_neutralised`, `db02_fts_operators_are_neutralised`, `property_build_fts_query_never_panics` | — |
| T-09 | Injeksi formula CSV | Sel yang diawali `=`, `+`, `-`, `@` diberi awalan `'` | `ex01_csv_formula_is_neutralised` | — |
| T-10 | Kebocoran lewat log | `RingLogger` + 4 aturan redaksi (cookie/header auth, `password|pwd|csrf|token|phpsessid|resumptionToken=`, email, NIM 9–12 digit) | `lg01_sensitive_values_are_redacted`, `lg02_all_rules_compiled` | Pola rahasia baru di luar 4 aturan |
| T-11 | Perangkat hilang | Sandbox OS; `purge_portal_data` menghapus snapshot/kredensial turunan | `ffi` `purge`; `portal_store::purge_removes_everything_portal_related` | **Database TIDAK dienkripsi** (lihat §4) |
| T-12 | Rantai pasok crate | `Cargo.lock` di-commit, `--locked` di CI, `cargo deny check` + `rustsec/audit-check`, versi eksplisit tanpa `workspace = true` | run CI `51787800771` | Zero-day tanpa advisory |
| T-13 | Workflow disalahgunakan | `permissions:` minimum, tanpa `pull_request_target`, tidak ada `write-all` | `.github/workflows/*.yml` | Action pihak ketiga (pin mayor; `setup-android` v4) |
| T-14 | Membebani RAMA | Jeda sopan 1500 ms, satu koneksi, incremental + watermark, `Retry-After` dihormati | `hv01_two_pages_are_harvested_with_polite_delay`, `hv05_rate_limit_waits_long_enough` | Banyak pengguna serentak |

## 4. Keterbatasan yang dinyatakan terbuka

1. **Database lokal tidak dienkripsi pada v1.0.** `unimal.sqlite3` berisi KHS/KRS dalam bentuk polos di
   penyimpanan aplikasi. Mitigasi saat ini: sandbox OS + `purge_portal_data`.
   **Rekomendasi untuk AGENT-UI:** kecualikan database dari backup otomatis Android
   (`android:allowBackup="false"` atau `dataExtractionRules` yang mengecualikan `unimal.sqlite3`),
   dan tampilkan peringatan pada pengaturan "hapus data Portal".
2. **Zeroize bersifat best-effort.** `zeroize::Zeroizing` membersihkan salinan di Rust, tetapi salinan di
   runtime Kotlin (String/JSON), pustaka HTTP, dan buffer TLS di luar kendali core.
3. **Tanpa certificate pinning.** Akar kepercayaan adalah `webpki-roots` yang hanya terbarui lewat rilis
   aplikasi; tidak ada pin per-host karena sertifikat kampus dapat berganti tanpa pemberitahuan.
4. **Portal berjalan di HTTP polos.** Portal Unimal memang HTTP-only; core menolak secara bawaan dan
   hanya mengizinkan setelah persetujuan eksplisit pengguna (T-01).
5. **Selektor Portal belum terverifikasi** terhadap HTML nyata (`UnverifiedDefault`). Pengguna harus
   memasukkan profil sendiri; tidak ada data palsu yang dipalsukan sebagai nyata.
6. **Email pemilik repo** (`akunaiku2@gmail.com`) muncul sebagai *committer* pada riwayat git; itu
   identitas pemilik repositori, bukan data mahasiswa.
7. **Tidak ada data mahasiswa nyata** di tree maupun riwayat: fixture sintetis (`000000000`,
   `contoh@example.invalid`), dan `rama.admin@unimal.ac.id` adalah email publik dari respons OAI
   `Identify` institusi.

## 5. Checklist self-audit BAB 13.3

| Butir | Status | Bukti ringkas |
| :--- | :--- | :--- |
| 0 `metadataPrefix=rdf` | ✅ | gate CI + tes HV-11 (literal dirakit runtime) |
| 0 password/NIM asli | ✅ | fixture sintetis; pemindaian riwayat bersih |
| 0 `openssl-sys`, 0 `workspace = true` | ✅ | langkah "Reject OpenSSL and native-tls" + gate grep |
| 100% SQL berparameter (`rusqlite 0.44.0`, SQLite ≥ 3.54.1) | ✅ | `params!` saja; tes `bundled_sqlite_is_new_enough` |
| Host allowlist Portal & RAMA | ✅ | `unimal-net/src/allowlist.rs`; DL-01/02, PT-02/04 |
| Default `portal_allow_insecure_http = false` | ✅ | `TransportPolicy::default()`, `Settings::default()` |
| Zeroize password | ✅ | `unimal-portal/src/session.rs` (`Zeroizing`) |
| Nol `unwrap`/`todo!`/`unimplemented!` di runtime | ✅ | 0 kemunculan di `src` non-tes |
| Semua klien HTTP lewat factory TLS | ✅ | gate grep `reqwest::(Client|ClientBuilder)::(new|builder|default)` |
| `test-support` mati di `unimal-ffi` | ✅ | gate grep `unimal-ffi/Cargo.toml` |
| Workflow izin minimum | ✅ | `ci-rust.yml`, `ci-ffi-check.yml`, `core-bootstrap-lock.yml` |
| `ci-rust.yml` + `ci-ffi-check.yml` hijau (16 KB + Windows) | ✅ | run `51787800771` & `51787800803` |

Detail bukti per butir: `docs/core-audit.md`.

## 6. Temuan audit ini

| # | Temuan | Tingkat | Tindakan |
| :--- | :--- | :--- | :--- |
| S-1 | RUSTSEC-2026-0195: `quick-xml` `NsReader` alokasi tanpa batas → DoS memori | Tinggi (bila `NsReader`) | **Diperbaiki**: `quick-xml 0.38.4 → 0.43.0`; core hanya memakai `Reader` polos, tetap dinaikkan sebagai pertahanan berlapis |
| S-2 | `NetError::RateLimited`/5xx tidak ditandai *retryable* → harvester berhenti permanen saat 429 | Sedang | **Diperbaiki**: retry + `Retry-After`, tes `hv05` |
| S-3 | `[profile.release] strip = "symbols"` menghapus metadata `UNIFFI_META_*` | Rendah (fungsional, bukan keamanan) | **Diperbaiki**: `strip = "debuginfo"` |
| S-4 | `android-actions/setup-android@v3` gagal total (paket `tools` dihapus) → gate 16 KB tidak pernah jalan | Sedang (jaminan mutu) | **Diperbaiki**: `@v4` (disetujui pemilik repo) |
| S-5 | Database tidak terenkripsi | Sedang | **Diterima untuk v1.0**, didokumentasikan §4 + rekomendasi ke AGENT-UI (Issue handoff) |
| S-6 | Tanpa certificate pinning | Rendah | **Diterima**, didokumentasikan §4.3 |

Setiap temuan punya Issue `security` yang dapat ditelusuri (BAB 14.2 M5):

| Temuan | Issue | Keadaan |
| :--- | :--- | :--- |
| S-1 RUSTSEC-2026-0195 (`quick-xml`) | [#10](https://github.com/akunaiku2-ux/RAM-POR-RUST/issues/10) | ditutup — diperbaiki (0.43.0) |
| S-2 429/5xx tidak *retryable* | [#11](https://github.com/akunaiku2-ux/RAM-POR-RUST/issues/11) | ditutup — diperbaiki (retry + `Retry-After`) |
| S-3 `strip="symbols"` menghapus metadata UniFFI | [#12](https://github.com/akunaiku2-ux/RAM-POR-RUST/issues/12) | ditutup — diperbaiki (`strip="debuginfo"`) |
| S-4 `setup-android@v3` gagal → gate 16 KB mati | [#13](https://github.com/akunaiku2-ux/RAM-POR-RUST/issues/13) | ditutup — diperbaiki (`@v4`) |
| S-5 database tidak terenkripsi | [#14](https://github.com/akunaiku2-ux/RAM-POR-RUST/issues/14) | **terbuka (diterima v1.x)** |
| S-6 tanpa certificate pinning | [#15](https://github.com/akunaiku2-ux/RAM-POR-RUST/issues/15) | **terbuka (risiko diterima)** |

Temuan yang perlu ditindaklanjuti lintas agen dicatat sebagai Issue `handoff:core-to-ui`
(lihat §7), bukan dibiarkan implicit.

### 6.1 Temuan audit lanjutan (v1.1.0)

| # | Temuan | Tindakan |
| :--- | :--- | :--- |
| S-7 | `probe_portal_transport`, `portal_login_and_sync`, `portal_logout`, `cancel_download` ada di kontrak tetapi **tidak diekspor FFI**; dua di antaranya belum ada di engine | Diperbaiki (ADR-0009) + tes `ff03`, `ff04`; UI kini benar-benar dapat login Portal & membatalkan unduhan |
| S-8 | CORE-HC-09 menuntut flag `is_insecure_http` **dipancarkan**, bukan hanya tersedia sebagai metode | Diperbaiki: `PortalTransportReport` (selalu berisi flag + `warning`) dipakai `probe_portal_transport` dan `PortalSyncSummary` |
| S-9 | Jalur `unsafe` FD hanya berkomentar `// SAFETY:` tanpa tes | Diperbaiki: `ff04_fd_paths_write_and_reject_invalid_fd` |
| S-10 | Unduhan menampung seluruh badan di memori sebelum verifikasi; `cancel_download` tidak mungkin menghentikan transfer | Diperbaiki: baca per potongan `Response::chunk()`, kuota ditegakkan selama transfer, pembatalan diuji (`dl08` ×2) |

## 7. Rekomendasi untuk AGENT-UI

1. **Backup**: kecualikan `unimal.sqlite3` (dan WAL/SHM) dari backup otomatis; bila tidak, KHS bocor
   lewat Google Backup.
2. **Kredensial**: jangan menyimpan password di `SharedPreferences`/`DataStore`; kirim sekali ke core
   lalu nol-kan variabel Kotlin.
3. **HTTP Portal**: tampilkan peringatan eksplisit sebelum menyetel `portal_allow_insecure_http = true`
   (risiko T-01 di Wi-Fi publik).
4. **`.so` rilis**: AGP/Play menstrip simbol saat pengemasan; jangan mengaktifkan `strip = "symbols"`
   di mana pun yang menghasilkan `.so` untuk bindgen.
5. **Log**: jangan menulis NIM/password ke logcat; core sudah menyensor, tetapi UI dapat menambahkan
   lapisan kedua.

## 8. Perintah verifikasi

```bash
cd rust
cargo test --workspace --locked            # 212 tes, termasuk LG-01/02, DB-01/02, DL-01..07, PT-01..07
cargo deny check                           # lisensi + advisory + ban
cargo tree -i openssl-sys                  # harus gagal (tidak ada)
grep -rn "danger_accept" crates/           # harus kosong
grep -rnE "reqwest::Client(Builder)?::(new|builder|default)" crates/ --include='*.rs' | grep -v tls.rs  # kosong
```
