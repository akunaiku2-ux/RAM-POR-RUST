# ADR-0004: Model Portal pluggable & kejujuran selektor
- Status: Diterima
- Tanggal: 2026-12-25
## Konteks
HTML dalam login belum tersedia; dilarang mengarang selektor/data palsu (HC-07).
## Opsi yang dipertimbangkan
- Selektor karangan (ditolak: HC-07)
- Pluggable portal_selectors.toml + UnverifiedDefault jujur (dipilih)
## Keputusan
Profil bawaan verified=false, selektor kosong; parse_* → SelectorsNotVerified; import profil user tervalidasi (allowlist host, deny_unknown_fields, ≤64 KiB); test_parse_local_html tanpa jaringan; parser_mode verified_native/unverified_custom/imported_manual.
## Konsekuensi (positif, negatif, risiko)
Positif: jujur, dapat diaktifkan tanpa rombak aplikasi. Negatif: Portal belum fungsional sampai fixture tersensor tersedia (bukan blocker M2).
## Cara memverifikasi
Tes PT-01..PT-07 di ci-rust.
