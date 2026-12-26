# Kontrak API Core — Unimal One (core-contract-v0.1.0, dilengkapi di core-ready-v1.1.0)

> **Catatan v1.5.0 (aditif, kompatibel):** `list_rama_sets` ditambahkan sehingga set hasil
> `sync_rama_sets` (282 set pada server nyata) kini dapat dibaca UI tanpa permintaan jaringan baru.
>
> **Catatan v1.4.0 (aditif, kompatibel):** `reindex_rama_fts` ditambahkan sebagai penawar untuk
> drift indeks FTS yang dideteksi `self_check`. Tidak ada method lama yang berubah.
>
> **Catatan v1.3.2 (perbaikan diagnostik):** `self_check` menambah dua butir — `db_integrity`
> (`PRAGMA quick_check`) dan `fts_index_consistency` (deteksi indeks FTS tidak sinkron setelah
> tulisan terpotong). Nama butir lain tidak berubah; total 13 butir. Tidak ada perubahan tanda tangan.
>
> **Catatan v1.3.0 (aditif, kompatibel):** `get_rama_statistics` ditambahkan. Angka katalog
> (`records_live`, `records_tombstoned`, lampiran, bookmark, prodi, subjek, ukuran DB) dihitung
> **ulang dari tabel** setiap panggilan, sehingga tidak pernah basi. `SyncStatus::records_total_indexed`
> tetap ada tetapi bersifat **kumulatif** (tidak berkurang saat record dihapus) — UI yang menampilkan
> "jumlah record" harus memakai `get_rama_statistics` (ADR-0011).
>
> **Catatan v1.1.0 (aditif, kompatibel):** `probe_portal_transport` kini mengembalikan
> `PortalTransportReport` yang **selalu** memuat `is_insecure_http` (CORE-HC-09);
> `portal_login_and_sync` mengembalikan `PortalSyncSummary` dengan medan tambahan `transport`;
> `cancel_download` dan `portal_logout` kini benar-benar diekspor FFI dan diimplementasikan
> (ADR-0009). Tidak ada tanda tangan lama yang berubah.

Single Source of Truth API AGENT-CORE → AGENT-UI. Setiap fungsi: signature, pra-syarat, hasil, error, efek samping, contoh.

Profil release di `rust/Cargo.toml` TIDAK diwariskan ke workspace `windows/`; AGENT-UI mendefinisikan profilnya sendiri.

## RAMA API

- `sync_rama_sets` — pra: engine initialized. Hasil: (). Error: Network/Tls/Protocol. Efek: isi rama_sets. Contoh: sync_rama_sets().await
- `start_rama_sync(mode: QuickRecent | Full | Incremental)` — segera kembali, kemajuan via event. Error: SyncAlreadyRunning. Efek: harvester jalan.
- `pause_rama_sync` — hentikan <500ms. Hasil: ().
- `get_rama_sync_status` — Hasil: SyncStatus { mode, pages, records, state }.
- `list_rama_sets` — Hasil: `Vec<RamaSet { set_spec_raw, set_spec_decoded, set_kind, set_name }>`
  (urut `set_kind`, lalu `set_name`). Lokal, tanpa jaringan; `[]` bila `sync_rama_sets` belum pernah
  dijalankan. Dipakai UI untuk chip filter (status/jenis/subjek) — **jangan** memanggil `ListSets`
  berulang hanya untuk mengambil nama set.
- `reindex_rama_fts` — pra: engine initialized. Hasil: jumlah record yang terindeks ulang (u64).
  Efek: indeks FTS dikosongkan lalu dibangun ulang dari record hidup (satu transaksi `IMMEDIATE`);
  idempoten. Dipakai **hanya** bila `self_check` melaporkan `fts_index_consistency` gagal
  (mis. tulisan terpotong saat aplikasi mati). Panggil dari thread kerja UI — pada katalog besar
  operasi ini berjalan beberapa detik dan menahan lock database.
- `get_rama_statistics` — pra: engine initialized. Hasil: `RamaStatistics` (JSON) —
  `records_live`, `records_tombstoned`, `bookmarks`, `attachments_total`, `attachments_with_slot`,
  `attachments_downloaded`, `attachments_bytes`, `departments`, `subjects`, `database_bytes`,
  `pages_fetched_session`, `records_total_indexed` (kumulatif), `last_sync_at_ms`. Tanpa jaringan,
  tanpa data pribadi; biaya rendah (COUNT pada indeks + `PRAGMA page_count`).
- `search_rama_fts(query, filters, page)` — Hasil: SearchPage { items, total, has_more }. Lokal, tanpa jaringan.
  `filters` (JSON, semua opsional): `status`, `prodi_code`, `qualification_level`, `year_from`,
  `year_to`, `full_text_only`, **`set_spec`** (v1.6.0) dan **`subject_code`** (v1.7.0).
  `set_spec` = nilai persis `set_spec_raw` dari `list_rama_sets` (mis. `status=pub`, `driver`);
  kecocokan **utuh** pada elemen `set_specs`, bukan awalan, sehingga `status=pub` tidak menarik
  record `status=unpub`. `subject_code` = `Subject::code` dari `list_subjects` (bukan labelnya),
  dicocokkan tepat lewat `json_each`. **`advisor_name`** (v1.8.0) = salah satu
  `AdvisorSummary::display_names` dari `list_advisors`; dicocokkan sebagai substring tanpa beda
  huruf besar/kecil pada `raw`/`display` pembimbing (gelar/urutan nama tidak dinormalkan di SQL,
  jadi drill-down memakai `display_names` apa adanya). Field tak dikenal/absen = tanpa filter,
  jadi pemanggil lama tidak perlu berubah.
- `get_rama_record_detail(oai_id)` — Hasil: RamaRecord. Error: NotFound.
- `list_departments` — Hasil: Vec<Department>. Lokal.
- `list_advisors(query)` — Hasil: Vec<AdvisorSummary>. Lokal.
- `get_advisor_summary(name)` — Hasil: AdvisorSummary + coverage_note.
- `list_subjects` — Hasil: Vec<Subject>.
- `toggle_bookmark(oai_id)` — Hasil: status baru (atomik).
- `list_bookmarks` — Hasil: Vec<RamaRecord>.
- `download_attachment(att_id)` — Hasil: path lokal. Dapat dibatalkan. Error: SecurityBlocked/TooLarge/StorageFull.
- `cancel_download(att_id)` — idempoten. Efek: bila unduhan sedang berjalan, transfer berhenti pada
  potongan badan berikutnya; berkas `.part` tidak pernah menjadi berkas final. Error: EngineClosed.
- `get_cache_breakdown` — Hasil: { total_bytes, file_count }.
- `clear_pdf_cache(include_bookmarked)` — Hasil: byte dibebaskan. Default false.
- `export_records(oai_ids, format: Ris | BibTex | Csv)` — Hasil: Vec<u8> (maks 5000 record).
- `export_records_to_fd(ids, format, fd)` — Android SAF. Hasil: jumlah record.
- `copy_attachment_to_fd(att_id, fd)` — Android SAF. Hasil: byte ditulis.

## Diagnostik

- `self_check` — Hasil: `Vec<SelfCheckItem { name, ok, detail }>`, **tanpa jaringan**. 13 butir:
  `sqlite_version`, `fts5`, `db_integrity` (`PRAGMA quick_check(1)`), `fts_index_consistency`
  (baris `rama_fts_map` = record hidup; selisih → perlu reindex), `pragmas` (`foreign_keys` +
  `secure_delete`), `uketd_dc_parse`, `hex_setspec`, `gpa_math`, `redactor`, `redactor_rules`,
  `data_dir_writable`, `cache_dir`, `tls_config`. UI sebaiknya menjalankannya sekali saat pertama
  buka dan menampilkan butir yang `ok = false` apa adanya (CORE-HC-18: jangan menyembunyikan).

## Portal & Academic API

- `probe_portal_transport` — Hasil: `PortalTransportReport { status: HttpsAvailable | HttpOnlyAvailable
  { tls_failure } | Unreachable, is_insecure_http: bool, warning: string|null }`. `is_insecure_http`
  **selalu** diisi (CORE-HC-09): `true` bila Portal hanya tersedia lewat HTTP polos; `warning` berisi
  teks peringatan Wi-Fi publik siap tampil. FFI: async (Kotlin `suspend`), mengembalikan JSON.
- `set_allow_insecure_http_portal(bool)` — hanya via fungsi ini.
- `portal_login_and_sync(username, password)` — password di-zeroize, tidak pernah disimpan.
  Hasil: `PortalSyncSummary { snapshots_written, grade_changes, parser_mode, transport: PortalTransportReport }`.
  Error: InsecureHttpNotAllowed/InvalidCredentials/SelectorsNotVerified/EngineClosed. FFI: async (Kotlin `suspend`).
- `portal_logout` — menutup sesi Portal. Cookie jar hanya hidup selama satu pemanggilan
  `portal_login_and_sync` dan tidak pernah dipersistensikan, sehingga fungsi ini idempoten dan tidak
  menghapus data pengguna (CORE-HC-17).
- `purge_portal_data` — hapus snapshot + riwayat nilai.
- `get_portal_cached_snapshots` — Hasil: Vec<Snapshot>.
- `get_selector_profile_status` — Hasil: JSON string snake_case, mis. `"unverified_default"` /
  `"user_imported"` / `"verified"` (sebelumnya Debug Rust; diubah agar konsisten JSON — ADR-0010).
- `import_portal_selector_profile(toml_str)` — validasi allowlist.
- `test_parse_portal_html(kind, html_bytes)` — tanpa jaringan, tanpa simpan.
- `compute_gpa_what_if` — Hasil: GpaResult { ips, ipk, total_sks, ... }.
- `compute_target_ips` — Hasil: target IPS minimum (bulatkan ke atas).
- `save_gpa_scenario`, `list_gpa_scenarios`, `delete_gpa_scenario`.
- `list_schedule_conflicts`, `get_next_class_wib`, `plan_class_reminders`.
- `list_grade_events`, `mark_grade_events_read`.
- `list_campus_directory` — Hasil: Vec<CampusLink>.
- `get_redacted_logs` — Hasil: Vec<String> (sudah disensor).
- `get_settings`, `update_setting` — validasi rentang (rama_delay_ms 1000..=60000, kuota 100MiB..=20GiB, pengingat 0..=180).

## Status implementasi (v0.1.0)

Semua fungsi di atas Planned: M1–M3, terimplementasi pada core-ready-v1.0.0. Fungsi belum diimplementasikan boleh ada di kontrak dengan penanda Planned: M<n> (BAB 10.8).

## Pemetaan nama method (ADR-0010)

Nama pada dokumen ini adalah **acuan**. FFI kini menyediakan keduanya (aditif):

| Nama kontrak | Padanan FFI lama | Catatan |
| :--- | :--- | :--- |
| `search_rama_fts` | `search_rama` | JSON `SearchPage` |
| `sync_rama_sets` (async) | `start_rama_sets_sync` (latar) | async mengembalikan jumlah set |
| `download_attachment` (async) | `start_download_attachment` (latar) | async mengembalikan path |
| `get_redacted_logs` | `redacted_logs` | — |

Dijaga oleh tes `ff05_contract_method_names_are_exported`.
