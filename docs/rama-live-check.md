# Verifikasi Langsung RAMA — `https://rama.unimal.ac.id/cgi/oai2`

Tanggal: **2026-12-25** · Metode: `cargo run -p unimal-rama --example live_probe --locked`
(GitHub Actions, Ubuntu, TLS `rustls` + `webpki-roots` lewat factory `unimal-net/src/tls.rs`)
Run: **`51917080591`** (success, memuat `live_probe` + `live_sync`) — sebelumnya `51793397514`
dan `51792991245` memberi angka `Identify`/`ListSets` identik.

Aturan yang dipatuhi saat probe:

- satu permintaan per endpoint, jeda `1500 ms` (CORE-HC-08);
- **tidak pernah** meminta `metadataPrefix=rdf` (CORE-HC-02) — `MetadataPrefix` hanya punya
  varian `UketdDc` dan `OaiDc`, sehingga permintaan itu tidak dapat dibentuk;
- keluaran hanya **agregat**: tidak ada judul, penulis, NIM, email, maupun isi record yang
  dicetak atau disimpan (CORE-HC-03, BAB 4.3 "respons nyata DILARANG disimpan mentah").

## Hasil (verbatim dari log CI)

```text
LIVE identify https_status=200
LIVE identify bytes=2494
LIVE identify repository_name_ok=true
LIVE identify eprints_ok=true
LIVE identify protocol_2_0_ok=true
LIVE identify granularity=YYYY-MM-DDThh:mm:ssZ
LIVE identify deletedRecord=persistent
LIVE identify earliestDatestamp=2022-12-09T08:07:33Z
LIVE metadata_formats body_nonempty=true
LIVE metadata_formats has_uketd_dc=true
LIVE metadata_formats has_oai_dc=true
LIVE metadata_formats mentions_rdf=true
LIVE list_sets count=282
LIVE list_sets token_present=false
LIVE list_sets hex_like=43/282
LIVE list_sets decoded_sample=["status=inpress", "status=unpub", "status=submitted"]
LIVE list_records bytes=400887
LIVE list_records records=100
LIVE list_records attachments=379
LIVE list_records attachments_with_slot=379
LIVE list_records token_present=true
LIVE list_records error_code=none
LIVE list_records skipped=0
LIVE done
```

## Kesesuaian dengan ground-truth BAB 4.1 (wajib M0/4.3)

| Fakta 4.1 | Hasil probe 2026-12-25 | Status |
| :--- | :--- | :--- |
| `protocolVersion: 2.0` | `<protocolVersion>2.0</protocolVersion>` | ✅ sama |
| `repositoryName: RAMA Universitas Malikussaleh` | ditemukan di `Identify` | ✅ sama |
| Software `EPrints 3.3.16` | penanda `EPrints` ada di `Identify` | ✅ sama |
| `granularity: YYYY-MM-DDThh:mm:ssZ` | `YYYY-MM-DDThh:mm:ssZ` | ✅ sama |
| `earliestDatestamp: 2022-12-09T08:07:33Z` | `2022-12-09T08:07:33Z` | ✅ sama |
| `metadataPrefix=uketd_dc` tersedia | `has_uketd_dc=true` | ✅ sama |
| `oai_dc` tersedia sebagai fallback | `has_oai_dc=true` | ✅ sama |
| Pola `setSpec` hex masih berlaku | 43 dari 282 set berupa hex; contoh ter-decode `status=inpress`, `status=unpub`, `status=submitted` | ✅ sama |
| Halaman `ListRecords` + `resumptionToken` | 100 record, 379 lampiran (semua punya `docSlot`), token ada | ✅ sama |

**Catatan tambahan yang ditemukan probe:**

1. `deletedRecord=persistent` — klien **tidak** boleh berasumsi `transient`; hapus-lokal hanya terjadi bila
   header record benar-benar memuat `status="deleted"` (sudah diuji oleh `pa02_deleted_header_produces_tombstone`).
2. `ListMetadataFormats` **memang menawarkan `rdf`** di server. Ini memperkuat alasan CORE-HC-02: kita tidak
   pernah memintanya, dan tipe enum membuat permintaan itu mustahil dibentuk — bukan sekadar "tidak dipakai".
3. `ListSets` mengembalikan 282 set tanpa token; mayoritas set berupa subjek bebas (bukan hex), sehingga
   decoder hex wajib bersifat *passthrough* untuk nilai non-hex (diuji `property_decode_set_spec_never_panics`).

## Fallback `oai_dc` pada data nyata (run `51917080591`)

Satu permintaan `ListRecords&metadataPrefix=oai_dc` untuk membuktikan jalur cadangan bekerja pada
XML sungguhan, bukan hanya fixture:

```text
LIVE oai_dc bytes=334384
LIVE oai_dc records=100
LIVE oai_dc with_title=97
LIVE oai_dc with_pub_year=97
LIVE oai_dc skipped=0
LIVE oai_dc error_code=none
```

`with_title=97` dari 100 konsisten dengan `deletedRecord=persistent`: 3 record pada halaman itu
ber-*header* `status="deleted"` sehingga tidak membawa metadata (lihat bagian berikut). Parser tidak
melempar galat dan tidak melewati record apa pun (`skipped=0`).

## Sinkron end-to-end dua sesi (engine nyata, run `51916951074`)

Metode: `cargo run -p unimal-core --example live_sync --locked` — bukan probe HTTP mentah, melainkan
**engine** `unimal-core` yang sesungguhnya (`sync_rama` → `unimal-rama` → `unimal-db` pada SQLite
berkas nyata), dijalankan sebagai dua sesi terpisah dalam satu proses, masing-masing **satu halaman**
(`MAX_PAGES_PER_SESSION` tidak dinaikkan; sesi berhenti lewat `pause_rama_sync` saat event
`SYNC_PROGRESS` pertama). Total 3 permintaan jaringan ke server (1 per halaman + 1 diagnostik parser).

```text
LIVE_SYNC sesi_a_progress_pages=1
LIVE_SYNC sesi_a_outcome=Paused
LIVE_SYNC sesi_a_pages=1
LIVE_SYNC sesi_a_records=97
LIVE_SYNC sesi_a_state=Idle
LIVE_SYNC setelah_sesi_a_records=97
LIVE_SYNC halaman1_parsed=100
LIVE_SYNC halaman1_unique_ids=100
LIVE_SYNC halaman1_duplikat_dalam_halaman=0
LIVE_SYNC halaman1_tombstone=3
LIVE_SYNC halaman1_skipped_parser=0
LIVE_SYNC halaman1_token_present=true
LIVE_SYNC sesi_b_outcome=Paused
LIVE_SYNC total_records=200
LIVE_SYNC tombstones=3
LIVE_SYNC distinct_identifiers=200
LIVE_SYNC duplicates=0
LIVE_SYNC attachments=780
LIVE_SYNC attachments_with_slot=780
LIVE_SYNC token_present_after_resume=true
LIVE_SYNC pages_fetched_session=2
LIVE_SYNC records_total_indexed=197
LIVE_SYNC done
exit=0
```

### Arti angka 97 / 197 / 200 (bukan kehilangan data)

| Angka | Arti |
| :--- | :--- |
| `halaman1_parsed=100` | halaman pertama `uketd_dc` berisi 100 record, 100 `oai_identifier` unik |
| `halaman1_tombstone=3` | 3 di antaranya ber-*header* `status="deleted"` (tanpa metadata) |
| `sesi_a_records=97` | `records_upserted` = record **hidup** yang masuk indeks (100 − 3) |
| `setelah_sesi_a_records=97` | `COUNT(*) WHERE is_deleted = 0` → 97 (tombstone tidak dihitung) |
| `total_records=200` | baris `rama_records` = 97 hidup + 3 tombstone (sesi A) + 100 baris sesi B |
| `tombstones=3` | hanya tombstone dari halaman 1; halaman 2 tidak memuat record terhapus |
| `records_total_indexed=197` | 97 + 100 → penghitung hanya menambah `records_upserted` (bukan tombstone) |
| `pages_fetched_session=2` | dua halaman ter-commit (satu per sesi) — penghitung bertahan lintas restart |
| `distinct_identifiers=200` = `total_records`, `duplicates=0` | tidak ada baris ganda; `oai_identifier` unik |
| `token_present_after_resume=true` | `resumptionToken` tersimpan di `rama_sync_state` dan dipakai ulang setelah engine ditutup |
| `attachments=780`, `attachments_with_slot=780` | 379 (halaman 1) + 401 (halaman 2) lampiran, **semua** `doc_slot` terisi |

Karena itu selisih 200 − 197 = 3 **bukan** row yang hilang atau ganda: ketiganya baris tombstone yang
memang tidak boleh masuk FTS/indeks (`count_records`, `search`, `list_bookmarks` memakai
`is_deleted = 0`). Semantik ini dikunci tes regresi
`page_mixture_counts_only_live_records` (`unimal-db`), dan tombstones tetap tersimpan agar
`deletedRecord=persistent` tidak menghapus data lokal secara massal.

## Yang belum tercakup probe ini

- **Perangkat nyata** (Android arm64 / Windows): probe berjalan di runner Linux. Handshake TLS, parsing,
  dan kuota sudah terbukti; integrasi `.so` + JNI/UniFFI tetap perlu uji perangkat oleh AGENT-UI/pemilik repo.
- **Login Portal**: Portal berjalan di HTTP polos dan strukturnya belum punya sampel tersensor; status tetap
  `UnverifiedDefault` (jujur, lihat `docs/security.md` §4.5).
- **Unduhan lampiran nyata**: `dl*` hanya diuji dengan mock + kuota; mengunduh PDF asli akan menambah beban
  server tanpa manfaat verifikasi tambahan.
- **Sinkron multi-halaman penuh** (282 set / ratusan ribu record) tidak dijalankan: demi kesopanan server
  kampus hanya 3 halaman yang pernah diminta. Mekanisme yang dibuktikan adalah *resume* (`resumptionToken`
  bertahan lintas restart), bukan ketahanan *rate limit* pada ribuan halaman (diuji sintetis di `unimal-rama`).

## Verifikasi live ulang pada kode v1.4.0 (run `51932987996`) — BERHASIL

Dijalankan sekali lagi lewat workflow sementara untuk memastikan kode terbaru (v1.4.0) masih
menyinkron ke server kampus. Output dibundel ke satu annotation karena GitHub Actions membatasi
**10 annotation per langkah** — itu penyebab percobaan sebelumnya (`51932349750`) tampak "terputus
setelah 10 baris": eksekusinya berjalan penuh, hanya annotation-nya yang dipotong.

```text
LIVE_SYNC sesi_a_progress_pages=1 | LIVE_SYNC sesi_a_outcome=Paused | LIVE_SYNC sesi_a_pages=1
LIVE_SYNC sesi_a_records=97 | LIVE_SYNC sesi_a_state=Idle | LIVE_SYNC setelah_sesi_a_records=97
LIVE_SYNC halaman1_parsed=100 | LIVE_SYNC halaman1_unique_ids=100 | LIVE_SYNC halaman1_duplikat_dalam_halaman=0
LIVE_SYNC halaman1_tombstone=3 | LIVE_SYNC halaman1_skipped_parser=0 | LIVE_SYNC halaman1_token_present=true
LIVE_SYNC sesi_a_progress_pages=1 | LIVE_SYNC sesi_b_outcome=Paused | LIVE_SYNC total_records=200
LIVE_SYNC tombstones=3 | LIVE_SYNC distinct_identifiers=200 | LIVE_SYNC duplicates=0
LIVE_SYNC attachments=780 | LIVE_SYNC attachments_with_slot=780 | LIVE_SYNC token_present_after_resume=true
LIVE_SYNC pages_fetched_session=2 | LIVE_SYNC records_total_indexed=197 | LIVE_SYNC done
SINKRON exit=0 build_exit=0
```

Angka **identik** dengan run v1.2.1 (`51916951074`): 200 baris = 197 record hidup + 3 tombstone,
`duplicates=0`, 780 lampiran semuanya ber-`doc_slot`, resume token bertahan setelah engine ditutup.
Artinya serangkaian rilis v1.3.x–v1.4.0 (statistik, tes konkurensi, butir `self_check`,
`reindex_rama_fts`) **tidak mengubah perilaku sinkron**.

Workflow sementara untuk verifikasi ini dihapus setelah dipakai; branch hanya memuat tiga workflow
kontrak milik core.

## Verifikasi live `list_rama_sets` + filter set (v1.5.0–v1.6.0, run `51943183906`) — BERHASIL

Metode: `cargo run -p unimal-core --example live_sets --locked` (bukan probe mentah) terhadap
`https://rama.unimal.ac.id/cgi/oai2`, satu halaman `ListRecords` lalu `pause`, keluaran hanya agregat.

```
LIVE_SETS sets_written=282
LIVE_SETS sets_read=282
LIVE_SETS sets_per_kind={"driver": 1, "status": 4, "subject": 259, "type": 18}
LIVE_SETS sets_with_label=282
LIVE_SETS contoh_status=["Status = In Press", "Status = Published", "Status = Submitted", "Status = Unpublished"]
LIVE_SETS sync_outcome=Paused
LIVE_SETS records_live=97
LIVE_SETS records_tombstoned=3
LIVE_SETS attachments_total=379
LIVE_SETS tanpa_filter_total=95
LIVE_SETS filter_status name=Status = In Press total=0
LIVE_SETS filter_status name=Status = Published total=95
LIVE_SETS filter_status name=Status = Submitted total=0
LIVE_SETS filter_status name=Status = Unpublished total=0
LIVE_SETS status_terpakai=1
LIVE_SETS status_sum_total=95
LIVE_SETS filter_fiktif_total=0
LIVE_SETS live_db=97 live_sql=97
LIVE_SETS done
```

Yang dibuktikan pada data asli:

1. **282 set** hasil `ListSets` ditulis **dan dibaca kembali** oleh `list_rama_sets` (v1.5.0) —
   `sets_written == sets_read == 282`, seluruhnya berlabel manusia (`Status = Published`, dst.),
   sebaran jenis: 1 `driver`, 4 `status`, 259 `subject`, 18 `type`.
2. **Filter set benar-benar menyaring** (v1.6.0): `tanpa_filter_total=95` sama dengan
   `set_spec = Status = Published` → 95, sedangkan status lain 0 (halaman pertama hanya memuat
   record terbit). Nilai fiktif `status=tidak-ada-di-server` → **0**, jadi filter tidak pernah
   diabaikan.
3. Angka statistik konsisten: `records_live=97` (engine) = `live_sql=97` (SQLite langsung);
   3 tombstone; `search` bawaan menyaring ke 95 record terbit → selisih 2 adalah record non-terbit.

Catatan kejujuran: `attachments_total=379` pada run ini lebih kecil dari 780 pada run v1.2.1/v1.4.0
karena run ini **sengaja hanya mengambil satu halaman** (`sync_outcome=Paused`), bukan sinkron penuh.

