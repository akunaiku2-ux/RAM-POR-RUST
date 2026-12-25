# NOTICE-CORE — Unimal One (AGENT-CORE)

Aplikasi pendamping tidak resmi, tidak berafiliasi dengan Universitas Malikussaleh.

Lisensi: Apache-2.0 (Clean-room, unofficial student companion unless formally endorsed by UPT Puskom Unimal).

## Dependensi Rust (alasan satu baris)

- `rusqlite` (Apache-2.0/MIT) — SQLite bundled + FTS5, parameterized queries (HC-05).
- `uniffi` (MPL-2.0) — binding Kotlin Android via UniFFI 0.32.2.
- `reqwest` (MIT/Apache-2.0) — HTTP client dengan rustls, tanpa OpenSSL.
- `rustls` (Apache-2.0/MIT/ISC) — TLS client murni Rust.
- `webpki-roots` (MPL-2.0/CDLA-Permissive-2.0) — akar Mozilla tertanam.
- `tokio` (MIT) — runtime async multi-thread.
- `tokio-util` (MIT) — CancellationToken untuk sync yang dapat dibatalkan.
- `quick-xml` (MIT) — parser XML streaming OAI-PMH.
- `scraper` (MIT) — CSS selector Portal pluggable.
- `serde`, `serde_json`, `toml` (MIT/Apache-2.0) — serialisasi DTO, JSON, TOML profil.
- `thiserror` (MIT/Apache-2.0) — error bertipe.
- `sha2` (MIT/Apache-2.0) — checksum migrasi & hash stabil prodi.
- `zeroize` (MIT/Apache-2.0) — zeroize password Portal di RAM.
- `regex` (MIT/Apache-2.0) — redaktor log & parse department.
- `url`, `percent-encoding` (MIT/Apache-2.0) — validasi URL anti-SSRF.
- `time` (MIT/Apache-2.0) — format waktu OAI-PMH.

Setiap dependensi baru memerlukan alasan di file ini beserta lisensinya (BAB 5.3).
