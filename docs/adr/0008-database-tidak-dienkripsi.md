# ADR-0008: Database lokal tidak dienkripsi pada v1.0
- Status: Diterima (dicatat sebagai keterbatasan rilis)
- Tanggal: 2026-12-25
## Konteks
`unimal.sqlite3` menyimpan KHS/KRS/IPS-IPK di perangkat. Enkripsi penuh (SQLCipher atau
`rusqlite` + passphrase) menambah dependensi C, kunci, dan alur pemulihan yang belum ada di kontrak
`unimal-core`/`unimal-ffi` v1.0. BAB 13 meminta hal ini ditulis apa adanya, bukan disembunyikan.
## Opsi yang dipertimbangkan
- SQLCipher via `rusqlite` (`bundled-sqlcipher`) — menambah build C besar; mengubah jalur rilis Android/Windows
  dan menuntut manajemen kunci di UI (di luar lingkup core v1.0).
- Enkripsi tingkat berkas oleh UI (Keystore/DPAPI) — milik AGENT-UI, bukan core.
- **Tanpa enkripsi pada v1.0, dengan mitigasi + dokumentasi (dipilih)**.
## Keputusan
v1.0 tidak mengenkripsi database. Mitigasi: sandbox OS, `purge_portal_data` untuk menghapus snapshot
Portal, dan rekomendasi tegas ke AGENT-UI agar database dikecualikan dari backup otomatis serta tidak
disalin ke penyimpanan bersama.
## Konsekuensi (positif, negatif, risiko)
Positif: rilis tetap ringkas, tanpa kunci yang bisa hilang. Negatif: perangkat yang di-root / backup yang
bocor memperlihatkan data akademik. Risiko: sedang, diterima untuk v1.0.
## Cara memverifikasi
`docs/security.md` §4.1 dan Issue `handoff:core-to-ui` tentang pengecualian backup; `purge_portal_data`
diuji oleh `portal_store::purge_removes_everything_portal_related`.
