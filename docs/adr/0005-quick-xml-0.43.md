# ADR-0005: Naikkan `quick-xml` 0.38.4 → 0.43.0 (RUSTSEC-2026-0195)
- Status: Diterima
- Tanggal: 2026-12-25
## Konteks
`cargo deny check` menandai **RUSTSEC-2026-0195**: `NsReader` menambahkan satu `NamespaceBinding`
per deklarasi `xmlns` tanpa batas sebelum event diserahkan ke pemanggil, sehingga satu start tag
dapat memaksa alokasi besar (DoS memori). Remediasi resmi: `quick-xml >= 0.41.0`.
Core memakai `Reader` polos (bukan `NsReader`), jadi secara teknis tidak terkena jalur yang dilaporkan,
tetapi gate CI (`cargo deny` + `rustsec/audit-check`) tetap merah dan pertahanan berlapis lebih baik.
## Opsi yang dipertimbangkan
- Tetap 0.38.4 + `ignore` advisory di `deny.toml` + `.cargo/audit.toml` (ditolak: menyembunyikan temuan).
- Naik ke 0.41.0 (cukup untuk advisory, tetapi 3 rilis di belakang).
- **Naik ke 0.43.0 (dipilih)**: API berbasis `&str`, metadata lebih ketat, semua perbaikan namespace.
## Keputusan
`quick-xml = "0.43.0"`. Parser `unimal-rama` dimigrasikan dari API byte ke `&str`:
`local_name(&str)`, `QName::into_inner()`, `Attribute.value: Cow<str>`, `BytesText/BytesCData: AsRef<str>`,
`BytesRef` untuk entitas, `resolve_general_ref(&str)`.
## Konsekuensi (positif, negatif, risiko)
Positif: advisory hilang tanpa `ignore`; alokasi namespace dibatasi pustaka; atribut di-*decode* ke `str`.
Negatif: kode bergantung pada API 0.4x yang masih muda. Risiko: perubahan perilaku EOL/normalisasi —
diminimalkan karena core memakai `as_ref()` mentah dan menangani entitas lewat `Event::GeneralRef`.
## Cara memverifikasi
`cargo deny check` hijau; 79 tes parser (`PA-01..PA-16`, `HV-*`) lulus; `grep quick-xml rust/Cargo.lock` → 0.43.0.
