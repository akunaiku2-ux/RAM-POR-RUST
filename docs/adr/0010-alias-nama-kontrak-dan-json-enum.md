# ADR-0010: Alias nama method kontrak & enum sebagai JSON
- Status: Diterima
- Tanggal: 2026-12-25
## Konteks
Audit paritas permukaan API menemukan dua ketidaksesuaian yang akan langsung terasa oleh AGENT-UI:
1. Empat method pada `docs/contracts/core-api-spec.md` bernama lain di FFI: `search_rama_fts` → `search_rama`,
   `sync_rama_sets` → `start_rama_sets_sync`, `download_attachment` → `start_download_attachment`,
   `get_redacted_logs` → `redacted_logs`. UI yang mengikuti kontrak akan gagal memanggil nama tersebut.
2. `get_selector_profile_status` mengembalikan `format!("{:?}")` (`UnverifiedDefault`, PascalCase Rust),
   sedangkan seluruh FFI lain memakai JSON snake_case (`unverified_default`).
## Opsi yang dipertimbangkan
- **Mengubah nama FFI lama** (breaking) — ditolak: pemakai kontrak v1.0.0/v1.1.0 bisa rusak.
- **Menambah alias + menormalkan JSON (dipilih)** — aditif; nama kontrak berfungsi, nama lama tetap ada.
- Membiarkan selisihnya dan hanya mendokumentasikan — ditolak: integrasi tetap rawan salah nama.
## Keputusan
1. FFI mengekspor `search_rama_fts`, `sync_rama_sets` (async), `download_attachment` (async),
   `get_redacted_logs` sebagai pembungkus tipis nama lama.
2. `get_selector_profile_status` dan `import_portal_selector_profile` mengembalikan JSON snake_case.
3. `docs/contracts/events-and-errors.md` dirombak: seluruh 12 event memuat `code`, bentuk `payload_json`,
   dan penanda terminal; tabel 21 error memuat kolom "dapat dicoba ulang".
## Konsekuensi (positif, negatif, risiko)
Positif: nama kontrak = nama FFI; UI cukup mengikuti satu dokumen; enum tidak lagi ambigu.
Negatif: beberapa operasi punya dua nama (dokumentasi menandai mana yang acuan). Risiko: rendah, aditif.
## Cara memverifikasi
`cargo test -p unimal-ffi ff05_contract_method_names_are_exported` (memanggil keempat alias, memastikan
`get_selector_profile_status` = `"unverified_default"`), `cargo test -p unimal-core
every_event_has_unique_code_and_terminal_flag` (12 kode unik, 5 terminal).
