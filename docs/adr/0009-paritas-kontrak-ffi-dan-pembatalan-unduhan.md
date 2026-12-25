# ADR-0009: Paritas kontrak FFI, laporan transport, dan pembatalan unduhan
- Status: Diterima
- Tanggal: 2026-12-25
## Konteks
Audit kepatuhan (`docs/compliance-matrix.md`) menemukan tiga celah nyata pada rilis v1.0.0:
1. `docs/contracts/core-api-spec.md` mencantumkan `probe_portal_transport`, `portal_login_and_sync`,
   `portal_logout`, dan `cancel_download` — tetapi **tidak satu pun diekspor** oleh `unimal-ffi`, dan
   `portal_logout`/`cancel_download` bahkan belum ada di engine. Artinya UI tidak dapat login Portal atau
   membatalkan unduhan meski kontrak menjanjikannya.
2. CORE-HC-09 menuntut flag `is_insecure_http` **dipancarkan**, sedangkan kode hanya menyediakan metode
   penolong `PortalTransportStatus::is_insecure_http()` — UI harus menafsirkan enum sendiri.
3. CORE-HC-19 menuntut `unsafe` di modul FD disertai **tes**, sementara jalur `copy_attachment_to_fd` /
   `export_records_to_fd` hanya punya komentar `// SAFETY:`.
## Opsi yang dipertimbangkan
- **Mengubah kontrak agar sesuai implementasi** (menghapus 4 metode dari dokumen) — ditolak: UI butuh
  login Portal & pembatalan unduhan; menghapus janji kontrak menurunkan fungsi produk.
- **Menambah 4 metode + tipe laporan + tes FD (dipilih)** — aditif, tanpa memutus pemakai kontrak lama.
- Pembatalan unduhan dengan `futures`/`StreamExt` — ditolak: `reqwest::Response::chunk()` sudah tersedia
  sehingga tidak perlu dependensi baru.
## Keputusan
1. Engine: `portal_logout()`, `cancel_download(id)`, `probe_portal_transport_report()`; `PortalSyncSummary`
   mendapat medan `transport: PortalTransportReport`.
2. FFI: ekspor `probe_portal_transport` (async, JSON), `portal_login_and_sync` (async, password di
   `zeroize::Zeroizing`), `portal_logout`, `cancel_download`.
3. Model: `PortalTransportReport { status, is_insecure_http, warning }` — `is_insecure_http` selalu diisi.
4. Unduhan dibaca per potongan (`Response::chunk`) sehingga pembatalan menghentikan transfer dan kuota
   ditegakkan selama transfer; `.part` tidak pernah dipromosikan menjadi berkas final saat dibatalkan.
5. Semua `lib.rs` memakai atribut lint persis BAB 3.1 (deny `unwrap_used`/`expect_used`/`panic`/`todo`/
   `unimplemented`, `cfg_attr(test, allow(...))`).
## Konsekuensi (positif, negatif, risiko)
Positif: kontrak dan implementasi kembali sepadan; UI dapat login Portal, melihat peringatan HTTP polos,
dan membatalkan unduhan; jalur `unsafe` kini diuji. Negatif: dua metode FFI bersifat `async` (Kotlin
`suspend`) — pemanggil lama tetap kompatibel karena tidak ada tanda tangan yang berubah, hanya bertambah.
Risiko: `PortalSyncSummary` bertambah medan; konsumen yang mem-parse JSON secara ketat harus mengabaikan
medan baru (JSON aditif).
## Cara memverifikasi
- `cargo test -p unimal-ffi` → `ff03`, `ff04`; `cargo test -p unimal-core` → `summary_carries_insecure_http_flag`,
  `summary_with_https_has_no_warning`; `cargo test -p unimal-model` → `transport_report_always_carries_insecure_flag`;
  `cargo test -p unimal-rama` → `dl08_cancelled_before_start_sends_nothing`, `dl08_cancel_mid_body_stops_transfer`.
- Run CI `51793601398`: `fmt=0`, `clippy=0`, `test=0` (219 tes).
