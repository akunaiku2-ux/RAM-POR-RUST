# ADR-0011: Statistik katalog nyata vs penghitung kumulatif

- Status: Diterima
- Tanggal: 2026-12-25

## Konteks

`rama_sync_state.records_total_indexed` (skema BAB 6) bertambah setiap kali halaman di-commit
(`bump_page_counters` dengan `records_upserted`). Penghitung itu **kumulatif**: ia tidak berkurang
ketika sebuah record kemudian menjadi tombstone (`is_deleted = 1`, `deletedRecord=persistent`),
dan tidak berkurang bila record dihapus lokal. Pada verifikasi live dua sesi (run `51916951074`)
keadaan ini terlihat langsung: 200 baris tabel terdiri atas 197 record hidup + 3 tombstone,
sementara penghitung melaporkan 197 — selisih yang wajar untuk data baru, tetapi **akan melebar**
begitu ada record yang dihapus setelah sempat terindeks.

`SyncStatus` adalah kontrak yang sudah dipakai UI; mengubah arti `records_total_indexed` menjadi
"jumlah saat ini" akan merusak arti riwayat unduhan dan membuat angka turun tanpa sebab yang jelas.

## Opsi yang dipertimbangkan

1. **Ubah arti `records_total_indexed`** menjadi jumlah record hidup saat ini. Sederhana bagi UI,
   tetapi memutus arti historis (penghitung tidak lagi monoton) dan mengubah perilaku kontrak lama.
2. **Biarkan penghitung, dokumentasikan sebagai kumulatif**, UI memakai `list_departments` untuk
   perkiraan. Tidak menambah API, tetapi tidak ada sumber kebenaran untuk angka total.
3. **Tambah fungsi statistik aditif** `get_rama_statistics` yang menghitung ulang dari tabel
   (dipilih).

## Keputusan

- `records_total_indexed` **tetap kumulatif** dan artinya didokumentasikan eksplisit di
  `docs/contracts/core-api-spec.md`.
- Ditambahkan `RamaStatistics` + `unimal_db::records::statistics(conn)`,
  `unimal_core::Engine::get_rama_statistics()`, dan FFI `get_rama_statistics()` (JSON).
- Semua angka dihitung ulang per panggilan; tidak ada tabel cache baru, tidak ada migrasi.

## Konsekuensi (positif, negatif, risiko)

- Positif: UI punya satu sumber angka yang tidak bisa basi; tombstone, lampiran berslot, ukuran DB,
  dan jumlah subjek unik tersedia tanpa memindai katalog di sisi UI.
- Positif: tidak ada perubahan kontrak lama; rilis aditif (v1.3.0).
- Negatif: `COUNT(*)` pada `rama_records` berbiaya O(n) dengan n ± ratusan ribu (tetap < 50 ms pada
  SQLite lokal dengan indeks `is_deleted`); fungsi ini bukan fungsi "hot path".
- Risiko: bila kelak ditambahkan tabel statistik ter-cache, angka bisa menyimpang lagi — karena itu
  keputusan ini sengaja menolak cache.

## Cara memverifikasi

- Tes `statistics_report_real_counts_not_cumulative` (`unimal-db`): 2 record hidup + 2 lampiran
  (1 berslot) + 1 bookmark → `records_live = 2`, `attachments_with_slot = 1`, `subjects = 2`;
  setelah tombstone pada satu record → `records_live = 1`, `records_tombstoned = 1`,
  `attachments_total = 0`, sedangkan `records_total_indexed = 2` (kumulatif, sengaja lebih besar).
- Tes `ff05_contract_method_names_are_exported` memastikan method FFI benar-benar diekspor dan
  mengembalikan JSON dengan `records_live`, `records_tombstoned`, `database_bytes`.
- Bukti CI: lihat `docs/core-audit.md` (run v1.3.0).
