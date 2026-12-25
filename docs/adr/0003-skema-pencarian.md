# ADR-0003: Skema SQLite & pencarian FTS5
- Status: Diterima
- Tanggal: 2026-12-25
## Konteks
Perlu skema V001__initial.sql (BAB 6) + FTS5 + upsert yang menjaga bookmark + migrasi checksum.
## Opsi yang dipertimbangkan
- INSERT OR REPLACE (ditolak: CASCADE lampiran, hilang bookmark)
- Upsert ON CONFLICT DO UPDATE tanpa sentuh bookmark (dipilih)
## Keputusan
DDL BAB 6 verbatim; pragma WAL/NORMAL/foreign_keys/busy_timeout/secure_delete; migrasi include_str! + checksum SHA-256 LF; FTS5 unicode61 remove_diacritics 2; build_fts_query token berkutip.
## Konsekuensi (positif, negatif, risiko)
Positif: no data loss (HC-17), anti-injeksi (HC-05). Negatif: V001 beku setelah rilis; perubahan via V002.
## Cara memverifikasi
Tes DB-01..DB-06 di ci-rust.
