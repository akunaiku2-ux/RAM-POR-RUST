# Laporan Akhir AGENT-CORE

- **Bukti live v1.5.0 + v1.6.0 (run `51943183906`):** `sets_written=282` = `sets_read=282`
  (1 `driver`, 4 `status`, 259 `subject`, 18 `type`), filter `Status = Published` → 95 dari
  `tanpa_filter_total=95`, status lain 0, nilai fiktif 0, `records_live=97` = hitungan SQLite 97.
  Detail: `docs/rama-live-check.md`.
- **Tag terbaru:** `core-ready-v1.8.0` → `04fe6f7fbe7253d0419ec63c6e6f960f339fa1e7` (`04fe6f7`)
  (minor aditif: `SearchFilters::advisor_name` — drill-down pembimbing; 230 tes)
- **Tag terbaru (terbit):** `core-ready-v1.7.0` → `8c6f14f7ae40a4062bf3a4b3e60761b7686f1a7a` (`8c6f14f`)
  (minor aditif: `SearchFilters::subject_code` — chip subjek menyaring katalog; 229 tes)
- **Tag terbaru (terbit):** `core-ready-v1.6.0` → `ebd88ee8cca604d6f589e70de4019ee1bc48abc6` (`ebd88ee`)
  (minor aditif: `SearchFilters::set_spec` — pencarian dapat disaring per set RAMA; 228 tes)
- **Tag terbaru (terbit):** `core-ready-v1.5.0` → `ab0f9a4795f2bd167cc6dde3f6750df031d4d2f0` (`ab0f9a4`)
  (minor aditif: `list_rama_sets` — 282 set hasil `sync_rama_sets` kini dapat dibaca UI; 227 tes)
- **Tag sebelumnya (v1.4.0):** `core-ready-v1.4.0` → `b683b77c9d8bf991dff1cc2c75b0a7a0036fccb8` (`b683b77`)
  (minor aditif: `reindex_rama_fts` — perbaikan indeks FTS setelah drift; 226 tes)
- **Tag sebelumnya (v1.3.2):** `core-ready-v1.3.2` → `3c2ef1d36b03d995d56aec51f99cf474b618b8e8` (`3c2ef1d`)
  (diagnostik: `self_check` mendeteksi korupsi DB + indeks FTS tidak sinkron; 225 tes)
- **Tag sebelumnya (v1.3.1):** `core-ready-v1.3.1` → `20ea2008cadef665b4734bf7960e3352c7ee946d` (`20ea200`)
  (tes konkurensi baca-sambil-tulis, indeks dokumentasi + runbook)
- **Tag sebelumnya (v1.3.0):** `core-ready-v1.3.0` → `5b16cc7e779c736e70775f481ad8e9d2659e5b9d` (`5b16cc7`)
  (minor aditif: `get_rama_statistics` — angka katalog nyata, ADR-0011; 223 tes)
- **Navigasi dokumentasi:** `docs/README.md` (indeks) dan `docs/runbook-operasi.md`
  (prosedur rilis, verifikasi live, pemulihan saat CI/git bermasalah).
- **Tag sebelumnya (v1.2.1):** `core-ready-v1.2.1` → `3a674154319fc60d0a3cc922fae69527056bc073` (`3a67415`)
  (patch: verifikasi sinkron live end-to-end + fallback `oai_dc` nyata + tes semantik tombstone)
- **Tag sebelumnya:** `core-ready-v1.2.0` → `581d01f0c82d0ce2b3736eaa0cdb357cb13dd416` (`581d01f`)
  (aditif: alias nama method kontrak, enum sebagai JSON, kontrak event lengkap)
- **Tag sebelumnya (v1.1.0):** `core-ready-v1.1.0` → `2a805daf892e1e52964b22f6a58bbfdfda97b9de` (`2a805da`)
- **Tag dasar:** `core-ready-v1.0.0` → `990f17253a0ff7c537123108956a6800dab73b4f` (`990f172`)
- **Toolchain:** Rust `1.100.1` (`rust/rust-toolchain.toml`), resolusi dependensi dari `rust/Cargo.lock` yang di-commit
- **CI (v1.5.0, PR #37 head → merge `ab0f9a4`):** `lint-test-audit` **pass** (227 tes),
  `android-arm64-16kb` + `windows-core-check` **pass**, `build-android` (4 m 22 s) + `build-windows`
  (2 m 11 s) milik AGENT-UI **pass**.
- **CI (v1.4.0, PR #31 head → merge `b683b77`):** `lint-test-audit` **pass** (226 tes),
  `android-arm64-16kb` + `windows-core-check` **pass**, `build-android` (3 m 3 s) + `build-windows`
  (2 m 28 s) milik AGENT-UI **pass**.
- **CI (v1.3.2, PR #29 head → merge `3c2ef1d`):** `lint-test-audit` (ci-rust) **pass**,
  `android-arm64-16kb` + `windows-core-check` (ci-ffi-check) **pass**, dan — karena AGENT-UI kini punya
  workflow sendiri di `main` — `build-android` (APK arm64 16 KB) **pass** serta `build-windows` **pass**.
  Artinya perubahan core ini tidak merusak APK Android maupun GUI Windows.
- **CI (v1.3.0, SHA yang di-tag `5b16cc7`):** `ci-rust` run `51921856428` **success**,
  `ci-ffi-check` run `51921856439` **success** (`lint-test-audit`, `android-arm64-16kb`,
  `windows-core-check` semuanya pass).
- **CI (v1.2.1, SHA yang di-tag `3a67415`):** `ci-rust` run `51919660485` **success**,
  `ci-ffi-check` run `51919660486` **success**.
- **CI (v1.2.0, SHA yang di-tag `581d01f`):** `ci-rust` run `51796875969` **success**,
  `ci-ffi-check` run `51796876058` **success**.
- **CI (v1.1.0, SHA `2a805da`):** `ci-rust` `51794759942`, `ci-ffi-check` `51794759902` — keduanya success.
- Run pendukung: `51796555694` (fmt/clippy/test, 221 tes), `51793397514` (probe live RAMA),
  `51917080591` (probe live + fallback `oai_dc`), `51916951074` (sinkron live dua sesi, `exit=0`),
  `51919365319` (fmt/clippy/test: 222 tes), `51921516731` (fmt/clippy/test v1.3.0: 223 tes,
  rincian `81+31+13+16+10+31+13+28`).
- **Verifikasi langsung RAMA:** probe nyata ke `https://rama.unimal.ac.id/cgi/oai2` (run `51917080591`) —
  `Identify` 200, `protocolVersion 2.0`, `earliestDatestamp 2022-12-09T08:07:33Z`,
  `uketd_dc`+`oai_dc` tersedia, 282 set (43 hex), 100 record, 379 lampiran berslot, token ada,
  0 record dilewati, `oai_dc` 100 record/97 bertitel/0 dilewati. Rincian: `docs/rama-live-check.md`.
- **Sinkron live end-to-end (engine nyata, bukan probe):** run `51916951074` `exit=0`, **diulang pada
  kode v1.4.0: run `51932987996` `exit=0` dengan angka identik** — sesi A berhenti
  `Paused` setelah 1 halaman (97 record hidup + 3 tombstone), engine ditutup, sesi B resume dari
  `resumptionToken` yang tersimpan: `total_records=200`, `distinct_identifiers=200`, `duplicates=0`,
  `attachments=780` (semua berslot), `pages_fetched_session=2`, `records_total_indexed=197`,
  `token_present_after_resume=true`. Rincian + arti angka 97/197/200: `docs/rama-live-check.md`.
- **Tes:** 227 lulus / 227 total, diabaikan: 0
- **16 KB:** semua segmen `LOAD` ber-*alignment* `0x4000` (bukti `llvm-readelf -l -W`)

```text
LOAD 0x000000 0x0000000000000000 0x0000000000000000 0x3500e8 0x3500e8 R   0x4000
LOAD 0x350100 0x0000000000354100 0x0000000000354100 0x36ff50 0x36ff50 R E 0x4000
LOAD 0x6c0050 0x00000000006c8050 0x00000000006c8050 0x090ca0 0x090fb0 RW  0x4000
LOAD 0x750d00 0x000000000075cd00 0x000000000075cd00 0x006a08 0x007790 RW  0x4000
16KB alignments OK: ['0x4000', '0x4000', '0x4000', '0x4000']
```

- **Windows:** `cargo check --target x86_64-pc-windows-msvc -p unimal-core --locked` **lulus**; `cargo test --target x86_64-pc-windows-msvc -p unimal-rama -p unimal-db --locked` **lulus**
- **Performa terukur:** DB-06 — 10.000 record sintetis, insert berkelompok (chunk 500) < 120 s; **p95 latensi pencarian = 2.992 µs** (~3,0 ms) dari 200 sampel; asersi batas 2.000.000 µs

## Selesai (v1.5.0 — set RAMA dapat dibaca)

- **Celah fungsional yang ditutup:** `sync_rama_sets` sudah menyimpan 282 set (status/jenis/subjek)
  tetapi **tidak ada cara membacanya** — data itu hanya bisa masuk, tidak pernah keluar. UI tidak bisa
  membuat chip filter tanpa memanggil `ListSets` berulang (boros dan tidak sopan ke server kampus).
- **API aditif `list_rama_sets`** (FFI JSON; `Engine::list_rama_sets`; `unimal_db::records::list_rama_sets`):
  mengembalikan `Vec<RamaSet>` terurut `set_kind` lalu `set_name`; `[]` bila belum pernah disinkronkan
  (bukan galat — set bersifat pelengkap).
- **227 tes** lulus; dijaga `list_rama_sets_returns_sorted_rows` (kosong → 4 baris → urutan jenis
  dan nama benar) dan `ff05` (method FFI diekspor, katalog kosong → `[]`).

## Selesai (v1.4.0 — perbaikan indeks FTS)

- **Penawar untuk drift**: `reindex_rama_fts` (FFI → u64) membangun ulang indeks FTS dari
  `rama_records` dalam satu transaksi `IMMEDIATE` (kosongkan `rama_fts` + `rama_fts_map`, isi ulang
  record hidup). Idempoten; dipakai hanya saat `self_check` melaporkan `fts_index_consistency` gagal.
- **Alur pemulihan lengkap di perangkat**: `self_check` mendeteksi → UI menampilkan butir gagal →
  `reindex_rama_fts()` memperbaiki → `search` kembali normal. Dijaga tes
  `reindex_repairs_drifted_fts` (indeks dirusak → 0 hasil → reindex → 3 hasil, `records_live=3`)
  dan `ff05` (method FFI benar-benar diekspor; katalog kosong → 0).
- **226 tes** lulus.

## Selesai (v1.3.1 / v1.3.2 — ketahanan konkurensi & diagnostik)

- **v1.3.1:** tes konkurensi DB `concurrent_reads_during_writes_stay_consistent` — 10 halaman × 100
  record ditulis sementara 2 thread UI menjalankan `search` + `count_records` + `statistics`; tidak ada
  galat dan angka akhir konsisten (1000 hidup, 1000 hit FTS). Plus `docs/README.md` (indeks dokumentasi)
  dan `docs/runbook-operasi.md` (prosedur rilis, verifikasi live hemat-permintaan, tabel pemulihan
  saat git/CI bermasalah). Catatan jujur: versi pertama tes ini tanpa jeda pembaca membuat job
  berjalan >8 menit karena 3 thread membanjiri mutex; dibatasi menjadi 2 pembaca berjeda 2 ms.
- **v1.3.2:** `self_check` kini mendeteksi **korupsi basis data** (`PRAGMA quick_check` → `db_integrity`)
  dan **indeks FTS tidak sinkron** setelah tulisan terpotong (`fts_index_consistency`: baris
  `rama_fts_map` vs record hidup). Dijaga tes `fts_drift_is_reported_as_failure` yang sengaja
  menghapus peta FTS dan menuntut self_check melaporkan `0/1 record terindeks`.
- **225 tes** lulus (db 32, core 14), `clippy -D warnings` + `fmt` bersih.

## Selesai (v1.3.0 — statistik katalog nyata)

- **Celah yang ditutup:** `SyncStatus::records_total_indexed` bersifat **kumulatif** (tidak berkurang
  saat record menjadi tombstone), sehingga UI bisa menampilkan angka basi — pada sinkron live angka
  itu 197 sementara tabel berisi 200 baris (197 hidup + 3 tombstone), dan selisih akan melebar setelah
  ada penghapusan. Keputusan + alasannya: **ADR-0011**.
- **API aditif baru `get_rama_statistics`** (FFI JSON, juga `Engine::get_rama_statistics` dan
  `unimal_db::records::statistics`): `records_live`, `records_tombstoned`, `bookmarks`,
  `attachments_total`, `attachments_with_slot`, `attachments_downloaded`, `attachments_bytes`,
  `departments`, `subjects` (unik via `json_each`), `database_bytes` (`page_count * page_size`),
  `pages_fetched_session`, `records_total_indexed`, `last_sync_at_ms`. Semua dihitung ulang dari
  tabel per panggilan — **tanpa cache, tanpa migrasi, tanpa jaringan**.
- **Dijaga tes:** `statistics_report_real_counts_not_cumulative` (2 hidup + 2 lampiran + 1 bookmark →
  setelah tombstone: `records_live=1`, `records_tombstoned=1`, `attachments_total=0`, sedangkan
  penghitung kumulatif tetap 2) dan `ff05_contract_method_names_are_exported` (method FFI benar-benar
  diekspor; JSON memuat `records_live`, `records_tombstoned`, `database_bytes`).
- **223 tes** lulus (DB 30 → 31), `clippy -D warnings` bersih, `fmt` bersih.
- Tidak ada perubahan/penghapusan method lama: rilis *minor* aditif → tag `core-ready-v1.3.0`.

## Selesai (v1.2.1 — verifikasi sinkron live end-to-end)

- **Engine nyata dijalankan ke server kampus**, bukan hanya probe HTTP: `unimal-core::sync_rama` →
  `unimal-rama` → `unimal-db` (SQLite berkas), dua sesi, satu halaman per sesi, total 3 permintaan.
  Hasil: resume lewat `resumptionToken` setelah engine ditutup **berhasil**, `duplicates=0`,
  `distinct_identifiers=200 = total_records`, 780 lampiran semuanya punya `doc_slot`.
- **Selisih hitungan dijelaskan, bukan ditutupi**: 200 baris = 197 record hidup + 3 tombstone
  (`deletedRecord=persistent`). Penghitung `records_total_indexed` memang hanya menambah record hidup;
  dikunci tes regresi baru `page_mixture_counts_only_live_records` (DB 30 → **222 tes** total).
- **Fallback `oai_dc` dibuktikan pada XML asli** (100 record, 97 bertitel, 0 dilewati).
- **Artefak contoh dipertahankan** sebagai bukti yang dapat dijalankan ulang:
  `rust/crates/unimal-core/examples/live_sync.rs`, `rust/crates/unimal-rama/examples/live_probe.rs`.
  Helper workflow sesi dan `ci-diag/` **dihapus** sebelum merge (branch akhir hanya memuat 3 workflow kontrak).
- Tidak ada perubahan API publik pada rilis ini (semver *patch*): tag `core-ready-v1.2.1`.

## Selesai (v1.2.0 — paritas permukaan API)

- **Nama method kontrak = nama FFI** (ADR-0010): `search_rama_fts`, `sync_rama_sets` (async),
  `download_attachment` (async), `get_redacted_logs` kini dapat dipanggil persis seperti tertulis di
  `docs/contracts/core-api-spec.md`; nama lama tetap ada sebagai padanan (tidak ada yang rusak).
- **Enum dikirim sebagai JSON**: `get_selector_profile_status` → `"unverified_default"`
  (sebelumnya `UnverifiedDefault` gaya Debug Rust) — konsisten dengan seluruh FFI lain.
- **Kontrak event dirombak**: `docs/contracts/events-and-errors.md` kini memuat 12 event dengan `code`,
  bentuk `payload_json`, penanda terminal, urutan normal sinkronisasi, serta tabel 21 error dengan kolom
  "dapat dicoba ulang" dan aturan UI (mis. `E_CANCELLED` bukan kegagalan).
- **Dijaga tes**: `ff05_contract_method_names_are_exported`,
  `every_event_has_unique_code_and_terminal_flag` (12 kode unik, tepat 5 terminal).

## Selesai (v1.1.0 — pekerjaan lanjutan setelah v1.0.0)

- **Paritas kontrak FFI** (ADR-0009): `probe_portal_transport` (async, JSON), `portal_login_and_sync`
  (async, password `zeroize`), `portal_logout`, `cancel_download` — sebelumnya tercantum di kontrak tetapi
  tidak dapat dipanggil UI.
- **CORE-HC-09 dipenuhi harfiah:** `PortalTransportReport { status, is_insecure_http, warning }` selalu
  dipancarkan; `PortalSyncSummary` memuat `transport`.
- **Pembatalan unduhan nyata:** badan dibaca per potongan (`Response::chunk()`), kuota ditegakkan selama
  transfer, pembatalan diuji (`dl08` ×2) tanpa dependensi baru.
- **CORE-HC-19 dipenuhi penuh:** jalur `unsafe` FD diuji (`ff04`).
- **Atribut lint BAB 3.1** dipasang di seluruh 9 crate (deny `unwrap_used`/`expect_used`/`panic`/`todo`/
  `unimplemented`, `cfg_attr(test, allow(...))`).
- **Verifikasi langsung RAMA (BAB 4.3)** dengan bukti mentah di `docs/rama-live-check.md`.
- **Matriks kepatuhan** `docs/compliance-matrix.md`: HC-01..20, BAB 12, 13.3, 14, 15 — setiap butir berisi
  bukti yang dapat dijalankan ulang.
- **Issue `security` per temuan** (M5): #10..#13 ditutup setelah perbaikan, #14/#15 terbuka sebagai risiko
  yang diterima.

## Selesai (v1.0.0)

- **M0** — Riset Agent Skills, `AGENTS-CORE.md`, `AGENTS.md`, `.gitignore`, `README.md`, `NOTICE-CORE.md`,
  `docs/rama-schema.md`, `docs/portal-mapping.md`, ADR-0001..0004, 3 dokumen kontrak, scaffold 9 crate,
  3 workflow BAB 11 verbatim, tag `core-contract-v0.1.0`.
- **M1** — `unimal-model`, `unimal-db` (skema STRICT + FTS5, migrasi ber-checksum), `unimal-rama`
  (setspec, sanitasi, parser `uketd_dc`/`oai_dc`, klien OAI, harvester sopan, downloader + LRU, eksportir
  RIS/BibTeX/CSV, ringkasan pembimbing). Matriks `SS`/`PA`/`HV`/`DL`/`EX`/`DB` lulus.
- **M2** — `unimal-portal` (transport HTTPS-first + allowlist + consent, sesi + zeroize, profil selektor
  pluggable, parser + snapshot) dan `unimal-academic` (IPS/IPK, what-if, retake, bentrok jadwal, diff KHS).
  Matriks `PT`/`AC` lulus.
- **M3** — `unimal-core` (`UnimalEngine`, event bus, katalog error, `RingLogger` + redaktor, `self_check`
  11 butir) dan `unimal-ffi` (UniFFI 0.32.2 proc-macro, 40+ metode JSON, `copy_attachment_to_fd`,
  `export_records_to_fd`, `catch_panic`), `uniffi-bindgen` lokal. Matriks `LG`/`FF` lulus, binding Kotlin
  terbentuk di CI, 16 KB terbukti, nol stub.
- **M4** — Tidak ada Issue `handoff:ui-to-core` saat audit (2026-12-25); dicatat di Status Board dan
  rekomendasi lintas agen diterbitkan sebagai Issue `handoff:core-to-ui`.
- **M5** — `docs/security.md` ditulis ulang: 14 ancaman (T-01..T-14) dengan mitigasi + bukti + sisa risiko,
  checklist 13.3 lengkap, 6 temuan audit (4 diperbaiki, 2 diterima & didokumentasikan).
- **M6** — Tag `core-ready-v1.0.0`, Status Board diperbarui, laporan ini.

## Belum diverifikasi

- **Sync langsung ke RAMA dari perangkat Android/Windows.** Endpoint nyata sudah diverifikasi dari runner
  Linux (lihat di atas + `docs/rama-live-check.md`), termasuk handshake TLS, klien, parser, **dan sinkron
  dua sesi dengan resume** pada data asli. Yang belum: menjalankannya di perangkat fisik dengan `.so` hasil CI.
- **Sinkron penuh seluruh katalog** (282 set, ratusan ribu record) belum pernah dijalankan ke server nyata;
  yang dibuktikan adalah mekanisme resume + dedup + lampiran pada 3 halaman, sisanya diuji sintetis.
- **Selektor Portal (status: `UnverifiedDefault`).** HTML Portal Unimal belum pernah dilihat agent; profil
  bawaan sengaja kosong dan menolak mem-parse (`SelectorsNotVerified`). Uji akhir memerlukan sampel HTML
  tersensor dari pengguna.
- **`.so` hasil CI belum dimuat di perangkat Android fisik** (16 KB alignment & binding Kotlin sudah
  dibuktikan secara statis di runner).

## Keterbatasan diketahui

1. Database lokal **tidak dienkripsi** pada v1.0 (sandbox OS + `purge_portal_data` sebagai mitigasi).
2. Zeroize password bersifat best-effort: salinan di runtime Kotlin, pustaka HTTP, dan buffer TLS berada
   di luar kendali core.
3. Tanpa certificate pinning; akar kepercayaan `webpki-roots` hanya terbarui lewat rilis aplikasi.
4. Portal Unimal HTTP-only; core menolak secara bawaan dan hanya mengizinkan lewat persetujuan eksplisit.
5. Profil selektor Portal belum terverifikasi terhadap HTML nyata.
6. `cargo-fuzz` tidak dijalankan (BAB 12.4 menyebutnya opsional, bukan gate).
7. `deletedRecord=persistent` pada server: klien hanya menghapus lokal bila header record memuat
   `status="deleted"` (diuji `pa02`), jadi tidak ada penghapusan massal saat server mengubah kebijakan.
8. Probe dan sinkron live hanya dijalankan dari runner Linux (bukan perangkat), dan hanya memakai 3
   permintaan `ListRecords` total (1 probe `uketd_dc`, 1 probe `oai_dc`, 2 halaman sinkron) agar tetap
   sopan terhadap server kampus.
9. Filter `advisor_name` (v1.8.0) memakai pencocokan **substring** pada nama pembimbing; `advisor_key`
   (yang menormalkan gelar & urutan nama) tidak dapat dihitung di SQL, jadi padanan "Muhammad Daud" vs
   "M. Daud" belum tentu bertemu. Solusi penuh butuh kolom ternormalisasi hasil migrasi — belum dibuat.
10. Verifikasi live diulang pada kode v1.4.0 (run `51932987996`, `exit=0`) dan hasilnya **identik**
   dengan v1.2.1. Percobaan pertama (`51932349750`) sempat terlihat "terputus" karena GitHub Actions
   membatasi 10 annotation per langkah, bukan karena kegagalan program.

## Keputusan penting (tautan ADR)

| ADR | Isi | Alasan singkat |
| :--- | :--- | :--- |
| `docs/adr/0001-brand.md` | Brand "Unimal One", `applicationId` `id.ac.unimal.one` | Identitas rilis |
| `docs/adr/0002-tls.md` | Satu factory TLS (`rustls` + `webpki-roots`, provider `ring`) | Tanpa OpenSSL; Android bebas CMake |
| `docs/adr/0003-skema-dan-pencarian.md` | SQLite STRICT + FTS5, token berkutip | Anti-injeksi, deterministik |
| `docs/adr/0004-model-portal.md` | Portal HTTP-first + profil selektor pluggable, bawaan kosong | Kejujuran data (CORE-HC-07) |
| `docs/adr/0005-quick-xml-0.43.md` | Naik `quick-xml` 0.38.4 → 0.43.0 | RUSTSEC-2026-0195 (DoS alokasi) |
| `docs/adr/0006-strip-debuginfo.md` | `[profile.release] strip = "debuginfo"` | `uniffi-bindgen --library` perlu symtab |
| `docs/adr/0007-setup-android-v4.md` | Pin `android-actions/setup-android@v4` | v3 gagal total; gate 16 KB tak pernah jalan |
| `docs/adr/0008-database-tidak-dienkripsi.md` | Database lokal tidak dienkripsi pada v1.0 | Lingkup kunci/pemulihan belum ada; didokumentasikan terbuka |
| `docs/adr/0009-paritas-kontrak-ffi-dan-pembatalan-unduhan.md` | Paritas kontrak FFI + laporan transport + unduhan yang dapat dibatalkan | Kontrak menjanjikan 4 metode yang belum ada; flag `is_insecure_http` belum dipancarkan |
| `docs/adr/0010-alias-nama-kontrak-dan-json-enum.md` | Alias nama method kontrak + enum sebagai JSON | Nama kontrak ≠ nama FFI; enum memakai format Debug |

## Yang dibutuhkan dari user

1. **Sampel HTML Portal tersensor** (dashboard, KRS, KHS, jadwal, transkrip) untuk memverifikasi
   `portal_selectors.toml` → status `Verified`. Tanpa itu Portal tetap `UnverifiedDefault` (jujur, bukan bug).
2. **Izin uji perangkat nyata**: satu sesi sinkron RAMA + login Portal di perangkat kampus (Wi-Fi kampus
   sering memblokir endpoint OAI; sediakan hotspot alternatif).
3. **Keputusan produk**: apakah v1.1 perlu enkripsi database (SQLCipher/`rusqlite` + passphrase perangkat)?
   Saat ini didokumentasikan sebagai keterbatasan, bukan cacat tersembunyi.

## Catatan untuk AGENT-UI

- Pakai kontrak di `docs/contracts/` pada tag terbaru; tidak ada perubahan API sejak
  `core-contract-v0.1.0` kecuali penambahan (terakhir: `get_rama_statistics`, v1.3.0).
- Untuk angka "jumlah record/lampiran/ukuran DB" pakai `get_rama_statistics()` (dihitung ulang dari
  tabel). `SyncStatus.records_total_indexed` bersifat **kumulatif** dan bisa lebih besar dari jumlah
  record hidup setelah ada penghapusan — jangan dipakai sebagai jumlah katalog (ADR-0011).
- Wajib: kecualikan `unimal.sqlite3` (+ `-wal`, `-shm`) dari backup otomatis Android.
- Jangan menyimpan password di `SharedPreferences`/`DataStore`; kirim sekali ke core lalu nol-kan.
- Tampilkan peringatan eksplisit sebelum `portal_allow_insecure_http = true` (risiko T-01 di Wi-Fi publik).
- `.so` yang dipakai `uniffi-bindgen` harus mempertahankan symtab (`strip = "debuginfo"`); AGP menstrip
  sendiri saat pengemasan APK.
- Event yang perlu ditangani UI: `E_SYNC_STARTED/PROGRESS/BACKING_OFF/COMPLETED/FAILED/PAUSED`,
  `E_DOWNLOAD_*`, `E_PORTAL_SYNCED`, `E_GRADE_CHANGED` (lihat `docs/contracts/events-and-errors.md`).
